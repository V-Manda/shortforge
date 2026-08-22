import { useDocumentTitle } from "../hooks/useDocumentTitle";

type FeatureScreenProps = {
  title: string;
  description: string;
};

export function FeatureScreen({ title, description }: FeatureScreenProps) {
  useDocumentTitle(`ShortForge - ${title}`);

  return (
    <section className="feature-screen">
      <p className="feature-kicker">ShortForge V1 scaffold</p>
      <h1>{title}</h1>
      <p className="feature-description">{description}</p>
    </section>
  );
}