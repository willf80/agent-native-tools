import { Kind } from './shapes';

export function Badge(props: { kind: Kind }) {
  return <span className="badge">{props.kind}</span>;
}
