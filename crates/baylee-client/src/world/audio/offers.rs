//! Transcript of each recorded offer in its original speaker's voice.
//! A custom pack can reuse an ID or a speaker cue for a different story.
//! Only play the recording when the displayed words also match.

use super::Recording;

pub(super) struct Offer {
    pub id: u16,
    pub recording: Recording,
    pub de: &'static str,
    pub en: &'static str,
}

pub(super) const OFFERS: &[Offer] = &[
    Offer {
        id: 1,
        recording: recording!("mira.welcome", "quest-bridge"),
        de: "Heute früh hab ich die Laternen zweimal angezündet. Beide Male gingen sie aus. Geh über die Nordbrücke und sprich mit Juna am Waldtor.",
        en: "I lit the lanterns twice this morning. Both times they went out. Cross the northern bridge and speak to Juna at the forest gate.",
    },
    Offer {
        id: 2,
        recording: recording!("juna.bridge", "quest-spark"),
        de: "Ich halte die Brücke! Besiege einen Gegner im Flüsterwald. Bring den ersten Funken zu Mira am Brunnen.",
        en: "I’ll hold the bridge! Defeat an opponent in Whisperwood. Take the first spark to Mira by the fountain.",
    },
    Offer {
        id: 3,
        recording: recording!("mira.welcome", "quest-dew"),
        de: "Er leuchtet! Aber wie lange noch? Frag Fen am westlichen Marktstand, wie wir das Licht bewahren können.",
        en: "It’s glowing! But for how long? Ask Fen at the western stall how we can keep the light alive.",
    },
    Offer {
        id: 4,
        recording: recording!("fen.dew", "quest-ember"),
        de: "Ein Tropfen Tau hält einen Funken frisch. Mein Geheimnis! Gewinne ein Duell im Flüsterwald und bring den zweiten Funken zu Sol am östlichen Marktstand.",
        en: "A drop of dew keeps a spark fresh. Trade secret! Win a duel in Whisperwood and take the second spark to Sol at the eastern stall.",
    },
    Offer {
        id: 5,
        recording: recording!("sol.charms", "quest-stroke"),
        de: "Silber hält die Glut. Aber hörst du, wie es summt? Frag Arel im Südosten des Marktplatzes nach dem Abendläuten.",
        en: "Silver holds the ember. But can you hear it humming? Ask Arel about the evening bells, southeast of the market square.",
    },
    Offer {
        id: 6,
        recording: recording!("arel.bells", "quest-light"),
        de: "Früher klang der dritte Schlag bis tief in den Wald. Gewinne noch ein Duell im Flüsterwald. Bring den dritten Funken zu Mira zurück.",
        en: "The third stroke used to carry deep into the woods. Win one more duel in Whisperwood. Take the third spark back to Mira.",
    },
    Offer {
        id: 7,
        recording: recording!("mira.welcome", "quest-sail"),
        de: "Die Laternen brennen wieder! Was hat Nela da aus dem Kanal gefischt? Sprich mit ihr am Südufer, östlich der Marktstände.",
        en: "The lanterns are burning again! What’s that Nela fished out of the canal? Talk to her on the south bank, east of the stalls.",
    },
    Offer {
        id: 8,
        recording: recording!("nela.sail", "quest-notes"),
        de: "Ein Segel voller Noten! Wetten, Bork kennt das Lied? Überquere die Brücke und frag den Fährmann westlich am Nordufer.",
        en: "A sail covered in music! I bet Bork knows the tune. Cross the bridge and ask the ferryman to the west on the north bank.",
    },
    Offer {
        id: 9,
        recording: recording!("bork.verse", "quest-verse"),
        de: "Bei der zweiten Strophe haben wir immer die Ruder eingezogen. Geh durch das Tor in den Flüsterwald. Frag Sela links vom Weg, wer das Fährlied pfeift.",
        en: "We always shipped our oars for the second verse. Go through the gate into Whisperwood. Ask Sela on the left of the path who’s whistling the ferry song.",
    },
    Offer {
        id: 10,
        recording: recording!("sela.whistle", "quest-pillars"),
        de: "Jori pfeift, wenn er Angst hat. Gewinne ein Duell im Flüsterwald, damit der Weg frei wird. Sprich mit Jori hinter den Säulen ganz im Norden.",
        en: "Jori whistles when he’s scared. Win a duel in Whisperwood to clear the path. Talk to Jori beyond the pillars at the far north end.",
    },
    Offer {
        id: 11,
        recording: recording!("jori.home", "quest-slice"),
        de: "Das Segel war mal Mamas Kuchenrezept. Sag Ida bei den Blumen südwestlich vom Brunnen in Sonnenhain, dass ich heimkomme.",
        en: "That sail used to be Mum’s cake recipe. Tell Ida by the flowers southwest of the fountain in Sonnenhain that I’m coming home.",
    },
    Offer {
        id: 12,
        recording: recording!("ida.cake", "quest-four"),
        de: "Vier Schläge. Ich hab mitgezählt. Folg dem Weg durch den Flüsterwald nach Norden ins Echogewölbe. Frag Oda am Eingang, was da läutet.",
        en: "Four strokes. I counted them. Follow the path north through Whisperwood to the Echo Vault. Ask Oda at the entrance what’s ringing.",
    },
    Offer {
        id: 13,
        recording: recording!("oda.foundry", "quest-forge"),
        de: "Mein Lehrling ist noch da drin! Besiege den Rußwächter im Westen der Eingangshalle. Sprich hinter dem ersten Bogen mit Pim.",
        en: "My apprentice is still in there! Defeat the Soot Warden on the west side of the entrance hall. Speak to Pim beyond the first arch.",
    },
    Offer {
        id: 14,
        recording: recording!("pim.sail", "quest-voice"),
        de: "Der Kantor hält Veitlin fest! Durchquere den gläsernen Chor nach Osten. Besiege den Kantor der Tiefe hinter dem nächsten Bogen. Such Veitlin im Westen dieses Saals.",
        en: "The Cantor’s holding Veitlin captive! Cross the glass choir to the east. Defeat the Cantor of the Deep beyond the next arch. Find Veitlin on the west side of that hall.",
    },
    Offer {
        id: 15,
        recording: recording!("veitlin.hall", "quest-echo"),
        de: "Besiege den Glockenhüter im nördlichsten Saal des Echogewölbes. Dann zähl mit Arel in Sonnenhain die drei Schläge der Abendglocke. Beim dritten hörst du mich.",
        en: "Defeat the Bellkeeper in the northernmost hall of the Echo Vault. Then count the three strokes of the evening bell with Arel in Sonnenhain. On the third, you’ll hear me.",
    },
];
