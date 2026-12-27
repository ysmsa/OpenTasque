export interface WordEntry {
  word: string;
  meaningTr: string;
  meaningEn: string;
}

const WORDS: WordEntry[] = [
  { word: "Serendipity", meaningTr: "Şans eseri güzel bir keşif yapma durumu", meaningEn: "Finding valuable things by pleasant chance" },
  { word: "Kaizen", meaningTr: "Sürekli ve küçük adımlarla iyileştirme", meaningEn: "Continuous improvement through small steps" },
  { word: "Epistemic", meaningTr: "Bilgiye ve bilme biçimine ilişkin", meaningEn: "Relating to knowledge and its validation" },
  { word: "Resilience", meaningTr: "Zorluklar karşısında esnek dayanıklılık", meaningEn: "Capacity to recover quickly from difficulties" },
  { word: "Heuristic", meaningTr: "Deneyime dayalı pratik problem çözme yöntemi", meaningEn: "Practical mental shortcut for problem solving" },
  { word: "Flow", meaningTr: "Yaptığın işe tamamen odaklanma hali", meaningEn: "State of complete immersion in an activity" },
  { word: "Lucid", meaningTr: "Açık, berrak ve kolay anlaşılır", meaningEn: "Expressed clearly and easy to understand" },
];

const HISTORY_EVENTS: Array<{ tr: string; en: string }> = [
  { tr: "1969 — ARPANET üzerinden ilk paket bağlantısı kuruldu.", en: "1969 — First ARPANET packet-switched link established." },
  { tr: "1991 — İlk web sayfası CERN'de yayınlandı.", en: "1991 — The first web page went live at CERN." },
  { tr: "1958 — Entegre devre (mikroçip) ilk kez gösterildi.", en: "1958 — The integrated circuit was first demonstrated." },
  { tr: "1968 — Douglas Engelbart bilgisayar faresini ve hipermetni tanıttı.", en: "1968 — Douglas Engelbart demonstrated the mouse and hypertext." },
  { tr: "1976 — Apple I bilgisayarı geliştirildi.", en: "1976 — The Apple I computer was built." },
  { tr: "2001 — Wikipedia yayına başladı.", en: "2001 — Wikipedia was launched." },
  { tr: "1983 — TCP/IP protokolü standart hale geldi.", en: "1983 — TCP/IP became the standard networking protocol." },
];

export function getDailyWord(date = new Date()): WordEntry {
  const dayIndex = Math.floor(date.getTime() / 86_400_000) % WORDS.length;
  return WORDS[Math.abs(dayIndex)];
}

export function getDailyHistory(date = new Date()): { tr: string; en: string } {
  const dayIndex = Math.floor(date.getTime() / 86_400_000) % HISTORY_EVENTS.length;
  return HISTORY_EVENTS[Math.abs(dayIndex)];
}
