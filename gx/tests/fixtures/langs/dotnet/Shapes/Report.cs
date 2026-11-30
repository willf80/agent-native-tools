using System;
using System.Collections.Generic;

namespace Shapes;

public class Report
{
    private readonly List<IShape> _shapes = new();

    [Obsolete("use a factory")]
    public void Register(Kind kind, double size)
    {
        if (size == 0)
        {
            return;
        }

        switch (kind)
        {
            case Kind.Round:
                _shapes.Add(new Circle(size));
                break;
            default:
                Log("unknown kind");
                break;
        }
    }

    public double Total()
    {
        double sum = 0;
        foreach (var shape in _shapes)
        {
            sum += shape.Area();
        }

        return sum;
    }

    private static void Log(string message)
    {
        Console.WriteLine(message);
    }
}
