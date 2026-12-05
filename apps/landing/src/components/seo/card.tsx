const palette = {
  ink: "#26251e",
  secondary: "#26251e99",
  accent: "#c4327f",
  sand: "linear-gradient(155deg, #efe4e7 0%, #dfd0d4 48%, #cdb9c0 100%)",
  paper:
    "linear-gradient(90deg, rgba(246, 232, 233, 1) 0%, rgba(246, 232, 233, 0.9) 45%, rgba(246, 232, 233, 0) 66%)",
};

const longestDescription = 110;

function shortened(text: string): string {
  if (text.length <= longestDescription) {
    return text;
  }
  const cut = text.slice(0, longestDescription);
  return `${cut.slice(0, cut.lastIndexOf(" "))}…`;
}

const markPath =
  "M13.38 93.25C12.30 92.75 11.06 91.59 10.64 90.67C7.90 84.65 7.46 67.32 9.76 56.21C11.41 48.29 14.70 39.62 18.55 33.04C22.23 26.75 30.45 18.61 36.94 14.79C45.47 9.79 57.21 6.55 66.87 6.54C75.01 6.53 75.69 7.68 73.60 17.96C72.23 24.69 72.18 25.52 73.12 25.15C73.70 24.91 77.17 23.71 80.82 22.48C91.11 19.02 92.40 20.30 92.34 33.99C92.23 59.32 79.33 78.44 55.91 87.99C45.36 92.29 38.89 93.59 26.47 93.88C17.94 94.09 14.90 93.94 13.38 93.25Z";

export type SocialCardProps = {
  eyebrow?: string;
  title: string;
  description: string;
  backdrop?: string;
  picture?: string;
};

export function SocialCard({ eyebrow, title, description, backdrop, picture }: SocialCardProps) {
  return (
    <div
      style={{
        width: "100%",
        height: "100%",
        display: "flex",
        position: "relative",
        background: palette.sand,
        color: palette.ink,
        fontFamily: "Geist",
      }}
    >
      {backdrop === undefined ? null : (
        <img
          src={backdrop}
          alt=""
          width={1200}
          height={630}
          style={{ position: "absolute", inset: 0, objectFit: "cover", objectPosition: "80% 50%" }}
        />
      )}
      {backdrop === undefined ? null : (
        <div
          style={{
            position: "absolute",
            top: 0,
            left: 0,
            width: 1200,
            height: 630,
            display: "flex",
            backgroundImage: palette.paper,
          }}
        />
      )}
      <div
        style={{
          display: "flex",
          flexDirection: "column",
          justifyContent: "space-between",
          width: 640,
          padding: "64px 72px",
        }}
      >
        <div style={{ display: "flex", alignItems: "center", gap: 14 }}>
          <svg viewBox="0 0 100 100" width={34} height={34} fill={palette.accent}>
            <path d={markPath} />
          </svg>
          <span
            style={{
              fontFamily: "Bricolage",
              fontSize: 30,
              fontWeight: 600,
              letterSpacing: "-0.01em",
              textTransform: "uppercase",
            }}
          >
            Blossom
          </span>
        </div>
        <div style={{ display: "flex", flexDirection: "column", gap: 20 }}>
          {eyebrow === undefined ? null : (
            <span style={{ fontSize: 26, color: palette.accent }}>{eyebrow}</span>
          )}
          <span
            style={{
              fontFamily: "Bricolage",
              fontSize: title.length > 40 ? 60 : 72,
              lineHeight: 1.05,
              letterSpacing: "-0.03em",
            }}
          >
            {title}
          </span>
          <span style={{ fontSize: 28, lineHeight: 1.35, color: palette.secondary }}>
            {shortened(description)}
          </span>
        </div>
      </div>
      {picture === undefined ? null : (
        <div style={{ display: "flex", flex: 1, alignItems: "center", justifyContent: "center" }}>
          <img src={picture} alt="" width={360} height={360} />
        </div>
      )}
    </div>
  );
}
