import { log, Sealed } from './util';

export interface Shape {
  area(): number;
  name(): string;
}

export enum Kind {
  Round = 'round',
  Square = 'square',
}

export type Sized = Shape & { size: number };

export abstract class Base implements Shape {
  abstract area(): number;

  name(): string {
    return 'shape';
  }
}

@Sealed()
export class Circle extends Base {
  constructor(private radius: number) {
    super();
  }

  area(): number {
    return Math.PI * this.radius ** 2;
  }

  get diameter(): number {
    return this.radius * 2;
  }
}

export const DEFAULT_RADIUS = 1;

export const makeCircle = (radius: number): Circle => {
  if (radius <= 0) {
    throw new Error('bad radius');
  }
  log('makeCircle');
  return new Circle(radius);
};

export function totalArea(shapes: Shape[]): number {
  let sum = 0;
  for (const s of shapes) {
    sum += s.area();
  }
  return sum;
}
