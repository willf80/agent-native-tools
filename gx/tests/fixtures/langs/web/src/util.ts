export function log(message: string): void {
  console.log(message);
}

export function Sealed() {
  return (target: Function) => {
    Object.seal(target);
  };
}
