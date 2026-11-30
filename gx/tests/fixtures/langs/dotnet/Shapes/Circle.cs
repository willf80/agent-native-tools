using System;

namespace Shapes;

public enum Kind
{
    Round,
    Square,
}

public class Circle : IShape
{
    private readonly double _radius;

    public Circle(double radius)
    {
        _radius = radius;
    }

    public double Diameter => _radius * 2;

    public double Area()
    {
        return Math.PI * _radius * _radius;
    }
}

public record Square(double Side) : IShape
{
    public double Area() => Side * Side;
}
