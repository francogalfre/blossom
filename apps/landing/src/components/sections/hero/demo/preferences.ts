export type Preferences = {
  hidesUntilNeeded: boolean;
  showsWhatRequestsDo: boolean;
  opensAtLogin: boolean;
};

export const initialPreferences: Preferences = {
  hidesUntilNeeded: false,
  showsWhatRequestsDo: true,
  opensAtLogin: true,
};
