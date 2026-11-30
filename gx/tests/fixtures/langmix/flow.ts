function Track() {
  return (target: unknown, key: string) => {};
}

@Track()
export class Engine {
  constructor(private power: number) {}

  @Track()
  start(level: number): string {
    if (level > 2) {
      return 'high';
    } else if (level > 1) {
      ignite(level);
    } else {
      ignite(0);
    }
    switch (level) {
      case 0:
        break;
      default:
        level = 1;
    }
    ignite(level);
    return 'ok';
  }
}

export function ignite(level: number): void {
  console.log(level);
}

export function build(): Engine {
  return new Engine(3);
}
