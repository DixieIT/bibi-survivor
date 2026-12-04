# Specifica: ondate e power-up

## Progressione delle ondate

La partita procede per ondate finite. Ogni ondata genera un contingente di nemici; la successiva inizia dopo aver eliminato tutti i nemici del contingente e una breve pausa. Il limite di nemici contemporaneamente presenti resta attivo.

| Ondata | Composizione e difficoltà |
|---|---|
| 1 | Scheletri melee. |
| 2 | Scheletri melee e arcieri. |
| 3 | Più arcieri rispetto all'ondata 2. |
| 4 | Più melee e arcieri. |
| 5 | Compaiono tank e maghi scheletri; i maghi lanciano sfere di fuoco in più direzioni. |
| 6+ | Aumenta progressivamente la presenza di tank e maghi. |
| 7+ | Compaiono gli sciamani (uno in più ogni due ondate): da lontano alzano un braccio al cielo e fanno cadere fiamme in più punti, una sotto il giocatore e le altre in diverse direzioni attorno a loro, ciascuna preceduta da un segnale a terra. |
| 8+ | Le sfere dei maghi sono di più e, dopo essere uscite, restano a girare intorno al mago per qualche secondo. |

Le sfere di fuoco dei maghi attraversano i muri e i maghi lanciano anche senza vedere il giocatore, così nascondersi dietro un ostacolo non basta.

## Boss

Ogni 10 ondate (10, 20, 30…), insieme ai nemici normali dell'ondata, sorge per primo il **Colosso d'Ossa**: un tank gigante (2,2 volte più grande) con 120 HP moltiplicati per il numero della decina (240 all'ondata 20…). Non viene respinto dai colpi e non perde il proprio attacco quando viene colpito; colpisce per 3 e carica sempre (4 danni), e la carica si ferma con un colpo di spada come per i tank caricatori. La sua vita è su una barra grande in basso; quando cade lascia 3 cuori e come ricompensa si sceglie un compagno (o un potenziamento, se lo si ha già).

## Varianti più forti

Alla nascita ogni nemico può diventare una variante più forte. La probabilità parte da una certa ondata, cresce a ogni ondata e si ferma a un tetto:

| Variante | Da ondata | Probabilità | Effetto |
|---|---|---|---|
| Arciere a salve | 3 | +12% per ondata, max 80% | Scaglia 3 frecce a ventaglio invece di una. |
| Arciere tiratore | 6 | +8% per ondata, max 60% | Frecce dorate che infliggono 2 danni; l'arciere è tinto d'oro. Si combina con le salve. |
| Sciamano dalle fiamme blu | 9 | +10% per ondata, max 70% | Fiamme blu che infliggono 1 danno in più di quelle rosse. |
| Tank caricatore | 5 | +10% per ondata, max 60% | Da media distanza, se vede il giocatore, si prepara lampeggiando e carica in linea retta (3 danni). Un colpo di spada lo ferma e lo stordisce; anche sbattere contro un muro lo stordisce. |

Gli sciamani hanno poca vita (3) che non cresce con le ondate; cresce invece il danno delle loro fiamme, di 1 ogni 4 ondate dalla loro comparsa.

Tank e maghi riutilizzano lo sprite scheletrico disponibile, distinguendosi per colore, statistiche e un accessorio: i tank portano un elmetto, i maghi un libro (aperto mentre lanciano).

## Ricompense

Dopo ogni ondata completata il gioco offre tre potenziamenti tra cui scegliere. I potenziamenti scelti restano attivi per la partita.

- **Slash:** livello 2 colpi più lunghi e alti, livello 3 danno doppio, livello 4 ogni colpo lancia un'onda. Prima si otteneva con le uccisioni.
- **Scudo:** uno scudo che assorbe 2 colpi al primo livello, uno in più per livello, ricaricato all'inizio di ogni ondata. Prima si otteneva ogni 15 uccisioni.
- **Dash:** scatto direzionale con invulnerabilità durante lo scatto.
- **Life steal:** ogni colpo andato a segno ha una probabilità di curare 1 HP (6% per livello).
- **Vortice di spadate:** attacco radiale che colpisce in tutte le direzioni. Al livello iniziale infligge il doppio del danno base della spada; i miglioramenti riducono il costo in stamina o aumentano i danni.
- **Stamina:** aumenta la stamina massima.
- **Danno lama** e **danno onda:** proposti solo quando lo slash è al livello 4. Il primo aumenta il danno dei colpi ravvicinati, il secondo quello delle onde a distanza; sono due potenziamenti separati, fino a 3 livelli ciascuno.

## Compagni

Sconfitto il boss dell'ondata 10, la ricompensa è la scelta di uno di tre compagni (se non se ne ha già uno; altrimenti un potenziamento normale), che da lì combatte al proprio fianco. Da quel momento il compagno compare tra i potenziamenti normali e sale fino al livello 3.

| Compagno | Livello 1 | Livello 2 | Livello 3 |
|---|---|---|---|
| **Pipistrello**: morde il nemico più vicino e cura il giocatore quanto il danno inflitto | 1 danno, cura 1, ogni 3 s | 2 danni, cura 2, ogni 2,6 s | 3 danni, cura 3, ogni 2,2 s |
| **Fuoco fatuo**: fiammelle che girano attorno al giocatore, distruggono frecce e sfere di fuoco ed esplodono quando un nemico si avvicina, colpendo tutti quelli intorno (difendono, non cacciano); illuminano il buio | 2 fiammelle, 2 danni, ricarica 3,5 s | 3 fiammelle, 2 danni, ricarica 3 s | 3 fiammelle, 3 danni, ricarica 2,5 s |
| **Corvo**: si lancia sugli arcieri, i maghi e gli sciamani (altrimenti sul nemico più vicino); è l'unico compagno che va a cercare i nemici lontani | 3 danni ogni 3 s | 5 danni ogni 2,5 s | 7 danni ogni 2 s |

## Controlli e interfaccia

Durante la scelta del potenziamento il combattimento si ferma. I tasti 1, 2 e 3 selezionano una proposta. Il tasto E attiva il dash e Q attiva il vortice, quando disponibile. L'interfaccia mostra l'ondata, la fase di pausa, le proposte e i livelli dei potenziamenti.

## Regole

- Il giocatore non riceve una ricompensa se è morto prima del completamento dell'ondata.
- Slash e scudo non si ottengono più con le uccisioni: sono ricompense di fine ondata come gli altri potenziamenti. I cuori lasciati dai nemici restano.
- La progressione delle composizioni continua oltre l'ondata 6, aumentando i nemici speciali senza rimuovere il limite simultaneo.
- Ogni ondata i nemici diventano gradualmente più forti: più vita (tranne gli sciamani), più velocità e attacchi più frequenti, con un tetto su velocità e frequenza.
