namespace Mix;

public class Engine
{
    public Engine(int power)
    {
    }

    public string Start(int level)
    {
        if (level > 2)
        {
            return "high";
        }
        else if (level > 1)
        {
            Ignite(level);
        }
        else
        {
            Ignite(0);
        }
        var name = level switch
        {
            0 => Ignite(0),
            _ => "other",
        };
        return name;
    }

    public static string Ignite(int level)
    {
        return "on";
    }

    public static Engine Build()
    {
        return new Engine(3);
    }

    public void Stop(int level)
    {
        switch (level)
        {
            case 0:
                break;
        }
        Ignite(level);
    }
}

public class EngineChecks
{
    [Microsoft.VisualStudio.TestTools.UnitTesting.TestMethodAttribute]
    public void Starts()
    {
        Engine.Ignite(1);
    }
}
