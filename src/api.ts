import { invoke } from "@tauri-apps/api/core";
export type Game = {
  root: string;
  version: string;
  realm: string;
  build: string;
  available: boolean;
  steam: boolean;
};
export type Query = {
  text: string;
  version: string;
  category: string;
  order: string;
  page: number;
  source?: string;
};
export type Entry = {
  query?: Query;
  expected?: string;
  link?: string;
  id: number;
  title: string;
  author: string;
  category: string;
  version: string;
  favorite: boolean;
  notes: string;
};
export const empty: Entry = {
  id: 0,
  title: "",
  author: "",
  category: "",
  version: "",
  favorite: false,
  notes: "",
};
export type Mod = {
  id: number;
  title: string;
  root: string;
  version: string;
  hash: string;
  files: { path: string; size: number }[];
};
export type Status = {
  games: Game[];
  inventory: {
    installed: Mod[];
    pending: unknown;
    undo: { old?: Mod; new?: Mod } | null;
  };
  running: boolean;
  size: number;
  version: string;
};
export type Preview = Mod & {
  source: string;
  signature: string;
  game: Game;
  conflicts: string[];
  kind: string;
};
export type Release = {
  version?: string;
  notes?: string;
  disabled?: boolean;
  ready?: boolean;
};
export const call = <T = void>(op: string, args: object = {}) =>
  invoke<T>("action", { r: { op, ...args } });
export type Translate = (key: string) => string;
export const mb = (n: number) =>
  n > 0 && n < 104858
    ? Math.ceil(n / 1024) + " KB"
    : (n / 1048576).toFixed(1) + " MB";
export const cats = [
  "Damage Panels",
  "Modpacks",
  "Hangars",
  "Icons",
  "Crosshairs",
  "Skins",
  "Sounds",
  "User Interface",
  "Minimaps",
  "Other",
  "Models",
  "Stats",
  "Tools",
];
export const pl: Record<string, string> = {
  "All versions": "Wszystkie wersje",
  "Local export": "Plik lokalny",
  Offline: "Offline",
  Details: "Szczegóły",
  Saved: "Zapisano",
  "Release notes": "Lista zmian",
  "Checking…": "Sprawdzanie…",
  Popular: "Popularne",
  Updated: "Zaktualizowane",
  New: "Nowe",
  loaded: "wczytano",
  "Load more": "Wczytaj więcej",
  "Import catalog": "Importuj katalog",
  "Live catalog unavailable": "Katalog online niedostępny",
  "WG Mods has no confirmed public feed for TreadDock. You can still use saved mods or import a trusted TreadDock JSON file.":
    "WG Mods nie udostępnia potwierdzonego źródła danych dla TreadDock. Możesz użyć zapisanych modów lub zaimportować zaufany plik JSON TreadDock.",
  "No package available": "Brak paczki",
  "Damage Panels": "Panele uszkodzeń",
  Hangars: "Garaże",
  Icons: "Ikony",
  Crosshairs: "Celowniki",
  Skins: "Skórki",
  Sounds: "Dźwięki",
  "User Interface": "Interfejs",
  Minimaps: "Minimapy",
  Models: "Modele",
  Stats: "Statystyki",
  Tools: "Narzędzia",
  "Preview a package before changing game files.":
    "Sprawdź paczkę przed zmianą plików gry.",
  "Downloads and changes to your mods will appear here.":
    "Tutaj pojawią się pobrania i zmiany w modach.",
  Garage: "Garaż",
  Battle: "Bitwa",
  Progress: "Postępy",
  Variants: "Warianty",
  Published: "Opublikowano",
  "Catalog updated": "Aktualizacja katalogu",
  "No matches": "Brak wyników",
  Reset: "Wyczyść",
  Cancelled: "Anulowano",
  "Publisher release": "Wydanie autora",
  Catalog: "Katalog",
  Retry: "Ponów",
  downloading: "Pobieranie",
  validating: "Sprawdzanie",
  "Choose a mod in Discover to preview its files.":
    "Wybierz mod w zakładce Odkrywaj, aby przejrzeć pliki.",
  "I checked the publisher release, requirements, file layout and Fair Play compliance.":
    "Sprawdziłem wydanie autora, wymagania, układ plików i zgodność z Fair Play.",
  "Last selection": "Ostatni wybór",
  "Search Mod Hub": "Szukaj w Mod Hub",
  Back: "Wstecz",
  "Loading Mod Hub…": "Ładowanie Mod Hub…",
  "Open a listing and choose a direct Mod Hub package.":
    "Otwórz stronę moda i wybierz bezpośredni pakiet z Mod Hub.",
  Home: "Start",
  Discover: "Odkrywaj",
  Installed: "Zainstalowane",
  Activity: "Aktywność",
  Settings: "Ustawienia",
  "Client detected": "Wykryto grę",
  "Game running": "Gra jest uruchomiona",
  "Select game": "Wybierz grę",
  "Open Game Center": "Otwórz Game Center",
  "Play on Steam": "Graj przez Steam",
  "Add game": "Dodaj grę",
  "Manage mods": "Zarządzaj modami",
  "Mod manager": "Menedżer modów",
  "Install mod": "Zainstaluj mod",
  "Your library": "Twoja biblioteka",
  "Browse mods": "Odkrywaj mody",
  "Open Mod Hub": "Otwórz Mod Hub",
  "Your game": "Twoja gra",
  "Game version": "Wersja gry",
  Region: "Region",
  Build: "Kompilacja",
  "Managed mods": "Zarządzane mody",
  "No managed mods yet": "Brak zarządzanych modów",
  "Get a package from Mod Hub, then preview its files here.":
    "Pobierz paczkę z Mod Hub i sprawdź jej zawartość tutaj.",
  "Check Fair Play rules": "Zasady Fair Play",
  "Independent companion": "Niezależna aplikacja",
  "All activity": "Cała aktywność",
  "Recent activity": "Ostatnie działania",
  "No activity yet": "Brak aktywności",
  Refresh: "Odśwież",
  Ready: "Gotowy",
  Cancel: "Anuluj",
  Close: "Zamknij",
  Minimize: "Minimalizuj",
  Maximize: "Maksymalizuj",
  Language: "Język",
  "Game installations": "Instalacje gry",
  "Application updates": "Aktualizacje aplikacji",
  "Check for updates": "Sprawdź aktualizacje",
  "No signing key or update feed configured.":
    "Nie skonfigurowano klucza lub kanału aktualizacji.",
  "Up to date": "Aktualna wersja",
  Download: "Pobierz",
  "Install and restart": "Zainstaluj i uruchom ponownie",
  Dismiss: "Ukryj",
  "Object cache": "Pamięć podręczna",
  "Clear unused": "Usuń zbędne",
  "Days to keep unused files": "Dni przechowywania zbędnych plików",
  "Installed mods": "Zainstalowane mody",
  "Manual and external files stay outside this inventory.":
    "Pliki ręczne i zewnętrzne pozostają poza rejestrem.",
  Remove: "Usuń",
  Update: "Aktualizuj",
  "Other version": "Inna wersja",
  "Undo last change": "Cofnij ostatnią zmianę",
  Recover: "Odzyskaj",
  Confirm: "Potwierdź",
  Files: "Pliki",
  "Check the current listing and Fair Play rules before restoring files.":
    "Przed przywróceniem sprawdź aktualną stronę moda i zasady Fair Play.",
  "Live catalog in browser": "Katalog online w przeglądarce",
  "Use Mod Hub for current versions, screenshots, verification and downloads. Saved entries below are local notes.":
    "Wersje, zdjęcia, weryfikacja i pliki są w Mod Hub. Poniżej są Twoje lokalne notatki.",
  "Saved mods": "Zapisane mody",
  "Save mod": "Zapisz mod",
  "Search title or author": "Szukaj tytułu lub autora",
  Favorites: "Ulubione",
  "Current version": "Aktualna wersja",
  "All categories": "Wszystkie kategorie",
  Recent: "Ostatnie",
  Modpacks: "Paczki modów",
  Interface: "Interfejs",
  Audio: "Dźwięk",
  Visuals: "Grafika",
  Other: "Inne",
  "No saved matches": "Brak wyników",
  Author: "Autor",
  Title: "Tytuł",
  Category: "Kategoria",
  "Notes and changelog": "Notatki i zmiany",
  Unknown: "Nieznana",
  Save: "Zapisz",
  Source: "Źródło",
  "Mod Hub link": "Link do Mod Hub",
  "Choose package": "Wybierz paczkę",
  "Optional direct archive URL": "Opcjonalny adres archiwum",
  "Expected SHA-256 (optional)": "Oczekiwany SHA-256 (opcjonalnie)",
  "Optional game version": "Opcjonalna wersja gry",
  "Preview files": "Podgląd plików",
  "Compatibility unknown": "Nieznana zgodność",
  "Declared version matches": "Podana wersja pasuje",
  "Not verified": "Brak weryfikacji",
  Conflict: "Konflikt",
  Install: "Zainstaluj",
  "External installer": "Instalator zewnętrzny",
  "Privileges and destination are set by the installer. Select this game folder. External changes cannot be rolled back.":
    "Uprawnienia i miejsce instalacji określa instalator. Wybierz ten folder gry. Zmian nie można cofnąć.",
  "I checked the current Mod Hub listing, requirements, file layout and Fair Play compliance.":
    "Potwierdzam aktualny wpis w Mod Hub, wymagania, układ plików i zgodność z Fair Play.",
  "I authorize running this exact installer.":
    "Zezwalam na uruchomienie tego instalatora.",
  "External installer exited. Changes unverified.":
    "Instalator zakończył pracę. Zmiany niezweryfikowane.",
  Working: "Praca w toku",
  Failed: "Błąd",
  Done: "Gotowe",
  "Open source": "Otwórz stronę",
  "Unknown authenticity": "Nieznane pochodzenie",
  "Last operation needs recovery": "Ostatnia operacja wymaga odzyskania",
  "Select a client in Settings.": "Wybierz grę w ustawieniach.",
  "Current client": "Bieżąca gra",
  "Choose a local file or paste a direct wgmods.net/media/ archive URL.":
    "Wybierz plik lub wklej adres archiwum wgmods.net/media/.",
  "Install from Mod Hub": "Instaluj z Mod Hub",
  "Download and inspect": "Pobierz i sprawdź",
  "Restart TreadDock?": "Uruchomić TreadDock ponownie?",
  Version: "Wersja",
  "Not affiliated with Wargaming": "Brak powiązań z Wargaming",
  "Installed for this version": "Zainstalowane dla tej wersji",
  "No client selected": "Nie wybrano gry",
  Library: "Biblioteka",
  "Go to Settings": "Otwórz ustawienia",
  "Local bookmarks": "Lokalne zakładki",
  "View all": "Pokaż wszystkie",
  "Remove selected": "Usuń zaznaczone",
  Detected: "Wykryto",
  Checked: "Sprawdzono",
  Installations: "Instalacje",
  Operation: "Operacja",
  "Download verified": "Pobrano i zweryfikowano",
};
