import { Report } from './report';
import { Kind } from './shapes';

describe('Report', () => {
  it('adds a circle', () => {
    const report = new Report();
    report.add(Kind.Round, 2);
  });
});
