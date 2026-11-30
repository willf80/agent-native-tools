export namespace Geometry {
  export const ORIGIN = 0;
  export function distance(a: number, b: number): number {
    return Math.abs(a - b);
  }
}

export let counter = 0,
  limit = 10;
