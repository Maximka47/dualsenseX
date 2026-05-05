using System;
using System.Collections.Generic;
using System.IO;
using System.IO.MemoryMappedFiles;
using System.Net;
using System.Net.Sockets;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.Json;
using System.Threading.Tasks;

[StructLayout(LayoutKind.Sequential, Pack = 4)]
unsafe struct AcrPhysics
{
    public int packetId;
    public float gas;
    public float brake;
    public float fuel;
    public int gear;
    public int rpms;
    public float steerAngle;
    public float speedKmh;
    public fixed float velocity[3];
    public fixed float accG[3];
    public fixed float wheelSlip[4];
    public fixed float wheelLoad[4];
    public fixed float wheelsPressure[4];
    public fixed float wheelAngularSpeed[4];
    public fixed float tyreWear[4];
    public fixed float tyreDirtyLevel[4];
    public fixed float tyreCoreTemperature[4];
    public fixed float camberRAD[4];
    public fixed float suspensionTravel[4];
    public float drs;
    public float tc;
    public float heading;
    public float pitch;
    public float roll;
    public float cgHeight;
    public fixed float carDamage[5];
    public int numberOfTyresOut;
    public int pitLimiterOn;
    public float abs;
}

[StructLayout(LayoutKind.Sequential, Pack = 4)]
struct AcrGraphics
{
    public int packetId;
    public int status;
    public int session;
}

class Program
{
    const string PHYSICS_SHM = "Local\\acpmf_physics";
    const string GRAPHICS_SHM = "Local\\acpmf_graphics";
    const string DSX_HOST = "127.0.0.1";
    const int DSX_PORT = 6969;
    const int POLL_MS = 33;

    static async Task Main()
    {
        Console.WriteLine("ACR Bridge starting...");

        using var udp = new UdpClient();
        var endpoint = new IPEndPoint(IPAddress.Parse(DSX_HOST), DSX_PORT);
        bool wasLive = false;

        while (true)
        {
            try
            {
                using var physicsFile = MemoryMappedFile.OpenExisting(PHYSICS_SHM);
                Console.WriteLine("Connected to physics shared memory!");

                MemoryMappedFile? graphicsFile = null;
                try
                {
                    graphicsFile = MemoryMappedFile.OpenExisting(GRAPHICS_SHM);
                    Console.WriteLine("Connected to graphics shared memory!");
                }
                catch
                {
                    Console.WriteLine("WARNING: No graphics shared memory, will always send.");
                }

                using var physicsAccessor = physicsFile.CreateViewAccessor();
                var graphicsAccessor = graphicsFile?.CreateViewAccessor();

                while (true)
                {
                    AcrPhysics physics;
                    physicsAccessor.Read(0, out physics);

                    // Detect active session from physics - car has RPMs and is moving
                    bool isLive = physics.rpms > 100 || physics.speedKmh > 0.5f;
                    Console.WriteLine($"rpms:{physics.rpms} speed:{physics.speedKmh:F1} brake:{physics.brake:F2} gas:{physics.gas:F2} isLive:{isLive}");

                    if (!isLive)
                    {
                        if (wasLive)
                        {
                            Console.WriteLine("Session ended, resetting triggers.");
                            SendReset(udp, endpoint);
                            wasLive = false;
                        }
                        await Task.Delay(500);
                        continue;
                    }

                    wasLive = true;

                    float maxWheelSlip;
                    unsafe
                    {
                        maxWheelSlip = MathF.Max(
                            MathF.Max(physics.wheelSlip[0], physics.wheelSlip[1]),
                            MathF.Max(physics.wheelSlip[2], physics.wheelSlip[3])
                        );
                    }

                    bool rightSlip = maxWheelSlip > 2.5f;
                    byte rightMode;
                    byte[] rightForces;

                    if (rightSlip)
                    {
                        rightMode = 0;
                        rightForces = [];
                    }
                    else
                    {
                        rightMode = 1;
                        int rightStrength = (int)MathF.Round(1 + physics.brake * 7.0f);
                        rightStrength = Math.Clamp(rightStrength, 1, 8);
                        rightForces = [0, (byte)rightStrength];
                    }

                    bool absActive = physics.abs > 0.001f;
                    bool leftLocked = absActive || (maxWheelSlip > 1.0f && physics.brake > 0.1f);
                    byte leftMode;
                    byte[] leftForces;

                    if (leftLocked)
                    {
                        leftMode = 6;
                        byte position = 5;
                        float amplitudeF = 1.0f + physics.abs * 4.0f + MathF.Min(3.0f, maxWheelSlip * 0.5f);
                        int amplitude = Math.Clamp((int)MathF.Round(amplitudeF), 1, 8);
                        byte freq = (byte)Math.Clamp(120 + (int)MathF.Round(MathF.Min(120.0f, maxWheelSlip * 20.0f)), 0, 255);
                        leftForces = [position, (byte)amplitude, freq];
                    }
                    else
                    {
                        leftMode = 0;
                        leftForces = [];
                    }

                    Console.WriteLine($"ABS={physics.abs:F3} slip={maxWheelSlip:F3} leftLocked={leftLocked} leftMode={leftMode} leftForces=[{string.Join(',', leftForces)}] rightMode={rightMode} rightForces=[{string.Join(',', rightForces)}]");
                    SendTrigger(udp, endpoint, 1, rightMode, rightForces);
                    SendTrigger(udp, endpoint, 0, leftMode, leftForces);

                    await Task.Delay(POLL_MS);
                }
            }
            catch (FileNotFoundException)
            {
                Console.WriteLine("Waiting for AC Rally to start...");
                if (wasLive) SendReset(udp, endpoint);
                wasLive = false;
                await Task.Delay(2000);
            }
            catch (Exception ex)
            {
                Console.WriteLine($"Error: {ex.Message}");
                await Task.Delay(2000);
            }
        }
    }

    static void SendReset(UdpClient udp, IPEndPoint endpoint)
    {
        SendTrigger(udp, endpoint, 0, 0, []);
        SendTrigger(udp, endpoint, 1, 0, []);
    }

    static void SendTrigger(UdpClient udp, IPEndPoint endpoint, int trigger, byte mode, byte[] forces)
    {
        var parameters = new List<int> { 0, trigger, mode };
        foreach (var f in forces) parameters.Add(f);

        var packet = new
        {
            instructions = new[]
            {
                new { type = 2, parameters = parameters.ToArray() }
            }
        };

        var json = JsonSerializer.Serialize(packet);
        var bytes = Encoding.UTF8.GetBytes(json);
        udp.Send(bytes, bytes.Length, endpoint);
    }
}