export interface Shape {
  area(): number;
}

export class Circle implements Shape {
  area(): number {
    return 3;
  }
}
