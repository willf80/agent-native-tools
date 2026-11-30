using Shapes;
using Xunit;

public class ReportTests
{
    [Fact]
    public void RegistersACircle()
    {
        var report = new Report();
        report.Register(Kind.Round, 2);
        Assert.Equal(12.566, report.Total(), 3);
    }
}
