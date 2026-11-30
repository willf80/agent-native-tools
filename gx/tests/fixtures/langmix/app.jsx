export function App(props) {
  return <div className="app">{render(props.items)}</div>;
}

const render = (items) => items.map((i) => <span>{i}</span>);
