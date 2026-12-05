import { showcases } from "./data";
import { ShowcaseItem } from "./item";

export function ShowcaseSection() {
  return (
    <>
      {showcases.map((showcase) => (
        <ShowcaseItem key={showcase.identifier} showcase={showcase} />
      ))}
    </>
  );
}
