import { Kind, Shape, makeCircle, totalArea } from './shapes';
import { log } from './util';

export class Report {
  private shapes: Shape[] = [];

  add(kind: Kind, size: number): void {
    if (size === 0) {
      return;
    }
    switch (kind) {
      case Kind.Round:
        this.shapes.push(makeCircle(size));
        break;
      default:
        log('unknown kind');
    }
  }

  print = (): void => {
    try {
      log(`total ${totalArea(this.shapes)}`);
    } catch (e) {
      log('failed');
    }
  };
}
