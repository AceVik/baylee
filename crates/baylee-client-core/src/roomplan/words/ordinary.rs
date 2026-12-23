//! Words that name nobody.
//!
//! A player may call themselves "me", "everyone" or "Team". Such a word in
//! the host's sentence means what it always means, so it is never taken for
//! that player: the lists here hold pronouns, quantifiers, roles, the things
//! of a room and what is commonly asked for them, in every language of the
//! interface whatever the host's own is. What the interface itself says
//! often in the host's language and in English counts as well.

use crate::i18n::{INTERFACE_TABLE, Lang};
use std::collections::{BTreeMap, BTreeSet};

/// How often the interface says a word before it counts as an ordinary one:
/// names stand in it too, in examples and credits.
const OFTEN: usize = 3;

/// For each language with spaces between its words, in the order of
/// [`Lang::ALL`].
const WORDS: [&str; 7] = [
    // English.
    "i me my mine myself you your yours yourself yourselves we us our ours ourselves he him his \
     himself she her hers herself it its itself they them their theirs themselves this that these \
     those who whom whose which what someone somebody something anyone anybody anything everyone \
     everybody everything every each all both any some many several few none nobody nothing no \
     one ones other others another rest remaining half same self host hosts hosting owner admin \
     leader boss guest guests visitor player players person persons people human humans man men \
     guy guys friend friends buddy opponent opponents enemy enemies foe foes ally allies partner \
     partners teammate teammates member members spectator spectators viewer viewers watcher bot \
     bots ai ais computer computers cpu npc model models machine program house team teams side \
     sides group groups pair pairs seat seats seating chair chairs place places position \
     positions spot spots slot slots table tables room rooms lobby game games match matches \
     round rounds turn turns order deck decks card cards commander commanders duel life lives \
     clock timer time mulligan mulligans format formats rule rules name names password code pin \
     list lists ban bans banlist invite invites invitation start starts starting begin begins \
     ready first second third fourth fifth sixth seventh eighth last next previous zero two \
     three four five six seven eight nine ten left right top bottom middle odd even free open \
     empty vacant new old red blue green white black yellow the a an and or but not with without \
     from to into in on at of off for by as is are be been do does done please put set sit sits \
     sitting stand move moves swap swaps switch change changes exchange trade make makes give \
     gives take takes add remove kick throw fill shuffle mix random randomly alternate \
     alternately alternating spread evenly balance let want should shall can could would will \
     must may have has had get gets there here now then also too only just so if than more less \
     again back out up down over between beside next opposite against versus vs strong strongest \
     weak weakest easy hard",
    // German.
    "ich mich mir mein meine meinen meiner meinem meines meins du dich dir dein deine deinen \
     deiner wir uns unser unsere unseren unserem ihr euch euer eure euren er ihn ihm sein seine \
     seinen seinem sie ihnen ihre ihren ihrem es man sich selbst selber dieser diese dieses \
     diesen diesem jener jene jenen wer wen wem wessen was jemand jemanden jemandem irgendwer \
     irgendjemand irgendeiner jeder jede jedes jeden jedem jedermann alle allen aller alles \
     beide beiden beides einige einigen manche mehrere viele keiner keine keinen keinem niemand \
     niemanden niemandem nichts anderer andere anderen anderes rest restliche restlichen übrige \
     übrigen hälfte gleiche gleichen selbe selben host gastgeber gastgeberin besitzer besitzerin \
     admin leiter leiterin chef chefin gast gäste gästen besucher spieler spielern spielers \
     spielerin spielerinnen person personen mensch menschen leute leuten freund freunde freunden \
     freundin gegner gegnern gegnerin partner partnerin mitspieler mitspielern mitspielerin \
     teamkollege teamkollegen verbündete verbündeten zuschauer zuschauern ki kis bot bots \
     computer rechner modell modelle programm haus team teams mannschaft mannschaften seite \
     seiten gruppe gruppen paar paare platz plätze plätzen sitz sitze sitzen sitzplatz \
     sitzplätze sitzordnung stuhl stühle stühlen stelle position positionen tisch tische raum \
     räume zimmer lobby spiel spiele partie partien runde runden zug züge reihenfolge reihe deck \
     decks karte karten kommandeur duell leben lebenspunkte uhr bedenkzeit zeit mulligan \
     mulligans format formate regel regeln name namen passwort kennwort liste sperrliste \
     bannliste einladung start starte starten beginn beginne beginnen fang anfang bereit erster \
     erste ersten zweiter zweite zweiten dritter dritte dritten vierter vierte vierten fünfter \
     fünfte sechster sechste letzter letzte letzten nächster nächste nächsten null eins zwei \
     drei vier fünf sechs sieben acht neun zehn ein eine einen einer einem eines links rechts \
     oben unten mitte gerade ungerade frei freie freien offen offene offenen leer leere leeren \
     neu neue neuen der die das den dem des und oder aber nicht mit ohne von vom zu zum zur in \
     im ins an am auf aus bei beim für als wie dass damit ist sind sei wird werden bitte setz \
     setze setzen sitzt sitze stell stelle stellen tausch tausche tauschen wechsel wechsle \
     wechseln änder ändere ändern mach mache machen gib gebe geben gibt nimm nehmen füge hinzu \
     entferne entfernen wirf werfen raus fülle füll füllen auffüllen misch mische mischen \
     zufällig zufällige abwechselnd abwechselnde verteile verteil verteilen gleichmäßig soll \
     sollen sollte kann können will wollen möchte muss müssen darf hat habe haben da hier jetzt \
     dann auch nur so wenn mehr weniger wieder zurück neben zwischen gegenüber gegen stark \
     starke schwach schwache rot blau grün weiß schwarz gelb",
    // French.
    "je me moi mon ma mes mien mienne tu te toi ton ta tes tien vous votre vos nous notre nos il \
     lui son sa ses sien elle elles ils eux leur leurs on soi se ce cet cette ces celui celle \
     ceux celles ça cela qui que quoi quel quelle quelqu quelque quelques quiconque chacun \
     chacune chaque tout toute tous toutes personne personnes plusieurs aucun aucune rien autre \
     autres autrui reste restants moitié même mêmes hôte hôtes hôtesse propriétaire admin chef \
     invité invités invitée invitées joueur joueurs joueuse joueuses humain humains gens ami \
     amis amie amies adversaire adversaires ennemi ennemis allié alliés partenaire partenaires \
     coéquipier coéquipiers équipier équipiers membre membres spectateur spectateurs ia ias bot \
     bots ordinateur ordinateurs modèle modèles programme maison équipe équipes camp camps côté \
     côtés groupe groupes paire paires siège sièges place places chaise chaises position \
     positions table tables salle salles salon partie parties jeu jeux manche tour tours ordre \
     deck decks paquet carte cartes commandant duel vie vies point points horloge temps mulligan \
     mulligans format formats règle règles nom noms liste listes invitation commence commencer \
     lance lancer démarre démarrer début prêt prêts prête premier première deuxième second \
     seconde troisième quatrième dernier dernière prochain suivant zéro un une deux trois quatre \
     cinq six sept huit neuf dix gauche droite haut bas milieu pair impair libre libres ouvert \
     vide vides nouveau nouvelle le la les de du des et ou mais ne pas avec sans à au aux en dans \
     sur sous par pour comme est sont soit être plaît svp mets mettre met mettez placer échange \
     échanger échangez change changer changez bouge bouger donne donner donnez prends prendre \
     ajoute ajouter enlève enlever retire retirer expulse expulser remplis remplir mélange \
     mélanger hasard aléatoire alternance alterne alterner répartis répartir veux voudrais doit \
     doivent peut peux avoir ont ici là maintenant puis aussi seulement si plus moins encore \
     entre contre fort forte faible rouge bleu vert blanc noir jaune",
    // Spanish.
    "yo mí mi me mis mío mía míos conmigo tú tu ti te tus tuyo usted ustedes vosotros vosotras os \
     vuestro vuestra nosotros nosotras nos nuestro nuestra nuestros él el ella ello ellos ellas \
     le les lo la los las su sus suyo se sí este esta estos estas esto ese esa esos esas eso \
     aquel aquella aquellos quien quién quienes que qué cual cuál alguien algo cualquiera \
     cualquier cada todo toda todos todas ambos ambas alguno alguna algunos algunas varios \
     varias muchos ninguno ninguna nadie nada otro otra otros otras resto demás restantes mitad \
     mismo misma mismos anfitrión anfitriona dueño dueña admin jefe jefa líder invitado invitada \
     invitados invitadas jugador jugadora jugadores jugadoras persona personas humano humanos \
     gente amigo amiga amigos amigas rival rivales oponente oponentes adversario adversarios \
     enemigo enemigos aliado aliados compañero compañera compañeros pareja parejas miembro \
     miembros espectador espectadores ia ias bot bots ordenador computadora máquina modelo \
     modelos programa casa equipo equipos bando bandos lado lados grupo grupos asiento asientos \
     silla sillas puesto puestos sitio sitios lugar lugares posición posiciones mesa mesas sala \
     salas partida partidas juego juegos ronda rondas turno turnos orden mazo mazos baraja \
     barajas carta cartas comandante duelo vida vidas punto puntos reloj tiempo mulligan \
     mulligans formato formatos regla reglas nombre nombres clave lista listas invitación \
     empieza empezar comienza comenzar inicia iniciar inicio listo listos primero primera primer \
     segundo segunda tercero tercera tercer cuarto cuarta último última siguiente próximo cero \
     uno una un unos dos tres cuatro cinco seis siete ocho nueve diez izquierda derecha arriba \
     abajo medio par impar libre libres abierto vacío vacíos vacía nuevo nueva de del y e o u \
     pero no con sin a al en por para como es son sea está están estar favor pon poner ponga \
     coloca colocar sienta sentar siente mueve mover cambia cambiar cambio intercambia \
     intercambiar da dar dale quita quitar añade añadir agrega agregar expulsa expulsar echa \
     echar llena llenar rellena rellenar mezcla mezclar azar aleatorio alterna alternar \
     alternados reparte repartir quiero debe deben puede pueden tiene tienen aquí ahora luego \
     también solo si más menos otra entre contra fuerte débil rojo azul verde blanco negro \
     amarillo",
    // Italian.
    "io me mi mio mia miei mie tu te ti tuo tua tuoi tue voi vi vostro vostra noi ci nostro nostra \
     nostri lui lei egli ella essi gli le lo la li loro suo sua suoi sue si sé questo questa \
     questi queste quello quella quelli quelle ciò chi che cosa quale qualcuno qualcuna qualcosa \
     chiunque qualunque ognuno ognuna ogni ciascuno tutto tutta tutti tutte entrambi entrambe \
     ambedue alcuno alcuni alcune molti nessuno nessuna niente altro altra altri altre resto \
     restanti rimanenti metà stesso stessa stessi host padrone proprietario ospite ospiti \
     ospitante admin capo giocatore giocatrice giocatori giocatrici persona persone umano umani \
     gente amico amica amici amiche avversario avversaria avversari nemico nemici alleato \
     alleati compagno compagna compagni partner membro membri spettatore spettatori ia bot \
     computer macchina modello modelli programma casa squadra squadre lato lati gruppo gruppi \
     coppia coppie posto posti sedia sedie sedile seduta sedute posizione posizioni tavolo \
     tavoli stanza stanze sala partita partite gioco giochi giro turno turni ordine mazzo mazzi \
     carta carte comandante duello vita vite punto punti orologio tempo mulligan formato formati \
     regola regole nome nomi parola lista liste invito inizia iniziare inizio comincia \
     cominciare avvia avviare pronto pronta pronti primo prima secondo seconda terzo terza \
     quarto quarta ultimo ultima prossimo zero uno una un due tre quattro cinque sei sette otto \
     nove dieci sinistra destra sopra sotto mezzo pari dispari libero liberi libera aperto vuoto \
     vuoti nuovo nuova il i di del dello della dei degli delle e ed o ma non con senza a al ai \
     alla alle da dal dai in nel nella su sul per come è sono sia essere favore metti mettere \
     siedi sedere sposta spostare scambia scambiare cambia cambiare cambio dare dà togli \
     togliere aggiungi aggiungere rimuovi rimuovere espelli riempi riempire mescola mescolare \
     caso casuale alterna alternare alternati distribuisci voglio vorrei deve devono può possono \
     ha hanno qui ora poi anche solo se più meno ancora tra fra contro forte debole rosso blu \
     verde bianco nero giallo",
    // Brazilian Portuguese.
    "eu me mim meu minha meus minhas comigo tu te ti teu tua você vocês vos nós nos nosso nossa \
     nossos ele ela eles elas lhe lhes o a os as seu sua seus suas dele dela deles se si este \
     esta estes estas isto esse essa esses essas isso aquele aquela aqueles quem que qual alguém \
     algo qualquer cada todo toda todos todas tudo ambos ambas algum alguma alguns algumas \
     vários muitos nenhum nenhuma ninguém nada outro outra outros outras resto demais restantes \
     metade mesmo mesma mesmos anfitrião anfitriã dono dona admin chefe líder convidado \
     convidada convidados convidadas jogador jogadora jogadores jogadoras pessoa pessoas humano \
     humanos gente galera amigo amiga amigos amigas adversário adversária adversários oponente \
     oponentes inimigo inimigos aliado aliados parceiro parceira parceiros companheiro \
     companheiros membro membros espectador espectadores ia ias bot bots computador máquina \
     modelo modelos programa casa time times equipe equipes lado lados grupo grupos dupla duplas \
     assento assentos cadeira cadeiras lugar lugares vaga vagas posição posições mesa mesas sala \
     salas partida partidas jogo jogos rodada rodadas turno turnos ordem baralho baralhos carta \
     cartas comandante duelo vida vidas ponto pontos relógio tempo mulligan mulligans formato \
     formatos regra regras nome nomes senha lista listas convite comece começar começa inicie \
     iniciar início pronto pronta prontos primeiro primeira segundo segunda terceiro terceira \
     quarto quarta último última próximo zero um uma uns dois duas três quatro cinco seis sete \
     oito nove dez esquerda direita cima baixo meio par ímpar livre livres aberto vazio vazios \
     vazia novo nova de do da dos das e ou mas não com sem em no na nos nas ao por para pra como é \
     são seja está estão estar favor coloque coloca colocar ponha pôr sente senta sentar mova \
     move mover troque troca trocar mude muda mudar dê dar dá tire tirar adicione adicionar \
     remova remover expulse expulsar encha encher preencha preencher embaralhe misture misturar \
     acaso aleatório alterne alternar alternados distribua distribuir quero deve devem pode \
     podem tem têm aqui agora depois também só mais menos ainda entre contra forte fraco \
     vermelho azul verde branco preto amarelo",
    // Russian.
    "я меня мне мной мною мой моя моё мои моего моей моих ты тебя тебе тобой твой твоя мы нас нам \
     нами наш наша наши вы вас вам вами ваш ваша он его ему него нему ним она её ей неё ней оно \
     они их им них ними свой своя своё свои себя себе сам сама сами этот эта это эти этого этих \
     тот та то те того тех кто кого кому кем что нибудь либо каждый каждая каждое каждого \
     каждому каждой все всех всем всеми всё весь вся всю оба обе обоих некоторые несколько многие \
     никто никого никому ничего другой другая другие другого другому других другим остальные \
     остальных остальным остальной остаток половина половину такой же хост хоста хосту ведущий \
     ведущего ведущему владелец хозяин хозяина админ лидер гость гостя гостю гости гостей \
     гостям игрок игрока игроку игроком игроки игроков игрокам игроками человек человека \
     человеку люди людей людям друг друга другу друзья друзей друзьям противник противника \
     противники противников соперник соперника соперники враг врага враги союзник союзника \
     союзники союзников партнёр партнёра партнёры напарник напарника участник участники \
     участников зритель зрителя зрители зрителей ии бот бота боту боты ботов ботам компьютер \
     компьютера модель модели моделей машина программа дом команда команды команде команду \
     команд командам сторона стороны сторону группа группы группу пара пары место места месте \
     мест местам местами стул стула стулья стульев позиция позиции стол стола столом комната \
     комнаты комнате комнату лобби игра игры игре игру партия партии партию раунд раунда ход \
     хода ходы ходов порядок колода колоды колоде колоду колод карта карты карту карт командир \
     дуэль жизнь жизни жизней очки очков часы часов время муллиган муллигана муллиганы формат \
     формата правило правила правил имя имени имена название пароль код список списка бан \
     приглашение начни начать начинай начинаем начало старт запусти запустить готов готова \
     готовы первый первая первое первого первому второй вторая второго второму третий третья \
     третьего четвёртый четвёртая последний последняя последнего следующий следующая ноль один \
     одна одно одного одному два две двух двум три трёх четыре четырёх пять шесть семь восемь \
     девять десять слева справа лево право верх низ середина чётный нечётный свободный свободное \
     свободные свободных свободно пустой пустое пустые пустых новый новая новое новые и или но а \
     не ни с со без от из до в во на над под у к ко по о об за для при про как чтобы есть быть \
     был будет пожалуйста посади посадить сядь сидит сидят сидеть сесть поставь поставить \
     поменяй поменять поменяйте измени изменить смени сменить сделай сделать дай дать возьми \
     добавь добавить убери убрать удали удалить выгони выгнать заполни заполнить перемешай \
     перемешать случайно случайный чередуй чередовать поочерёдно распредели распределить равномерно \
     хочу хотел должен должны может могут можно надо нужно здесь тут там сейчас теперь потом \
     затем тоже также только если больше меньше ещё снова между против сильный слабый красный \
     синий зелёный белый чёрный жёлтый",
];

/// Pieces of Japanese, Korean and Chinese, which are written without spaces
/// or with endings on the words. A name made of nothing else is no name.
const PIECES: [&str; 3] = [
    // Japanese.
    "私 わたし 僕 ぼく 俺 おれ 自分 我々 あなた 君 きみ 彼 彼女 彼ら みんな みな 皆 皆さん 全員 \
     全部 全て すべて 各自 各 それぞれ 誰 誰か だれ だれか 誰でも 他 ほか 他の その他 残り 両方 \
     半分 同じ 複数 ホスト 主催者 主催 管理者 リーダー オーナー ゲスト 客 お客 プレイヤー \
     プレーヤー プレイヤ 参加者 選手 人 人間 者 達 たち ら 友達 友人 フレンド 相手 対戦相手 敵 味方 \
     仲間 パートナー メンバー 観戦者 観戦 観客 ボット コンピューター コンピュータ モデル プログラム \
     ハウス チーム 組 側 グループ ペア 席 座席 席順 椅子 いす 場所 位置 テーブル 卓 ルーム 部屋 \
     ロビー ゲーム 対戦 試合 ラウンド ターン 順番 順 デッキ カード 統率者 デュエル 決闘 ライフ 点 \
     時計 時間 タイマー マリガン フォーマット ルール 名前 名 パスワード リスト 禁止 招待 開始 \
     スタート 始め 始めて 始める 準備 完了 最初 最後 次 前 番 番目 回 枚 つ 一 二 三 四 五 六 七 八 \
     九 十 左 右 上 下 中 偶数 奇数 空き 空席 空 新しい の に を は が と で も へ や か ね よ な から \
     まで より だけ さん くん ちゃん 様 さま して する します した せ させ させて ください 下さい \
     お願い 願い 座る 座らせ 座って 替え 替えて 交換 交代 入れ替え 変更 変え 変えて 変える 移動 追加 \
     削除 外す 外して 埋め 埋めて ランダム 交互 均等 渡 渡して これ それ あれ この その あの ここ \
     そこ あそこ いる いて ある なし ない です ます った て た い 強い 弱い 赤 青 緑 白 黒 黄色 お ご",
    // Korean.
    "나 저 내 제 나를 저를 나의 저의 우리 저희 너 네 당신 그 그녀 그들 모두 모든 전부 전원 전체 다 \
     다들 각자 각각 각 누구 누군가 아무나 아무도 다른 나머지 둘 둘다 양쪽 절반 같은 여러 자신 자기 \
     호스트 방장 주최자 관리자 리더 게스트 손님 플레이어 참가자 선수 사람 인간 명 친구 상대 상대방 \
     상대편 적 아군 동료 동맹 파트너 팀원 멤버 관전자 관전 관객 봇 컴퓨터 인공지능 모델 프로그램 \
     하우스 팀 편 조 그룹 짝 자리 좌석 의자 위치 테이블 방 로비 게임 대전 경기 라운드 턴 차례 순서 \
     덱 카드 커맨더 사령관 듀얼 결투 생명점 생명 라이프 점 시계 시간 멀리건 포맷 형식 규칙 룰 이름 \
     비밀번호 목록 리스트 금지 초대 시작 준비 완료 첫 첫번째 번째 번 마지막 다음 하나 셋 넷 다섯 여섯 \
     일곱 여덟 아홉 열 한 두 세 일 이 삼 사 오 육 칠 팔 왼쪽 오른쪽 위 아래 가운데 짝수 홀수 빈 비어 \
     새 새로운 은 는 가 을 를 와 과 랑 하고 에 에서 의 로 으로 에게 한테 도 만 님 씨 들 해 해줘 \
     해주세요 하세요 하게 합니다 줘 주세요 앉혀 앉아 앉히 앉게 바꿔 바꾸 교환 교체 변경 이동 옮겨 \
     추가 제거 삭제 빼 채워 섞어 무작위 랜덤 번갈아 고르게 주고 넘겨 이것 저것 여기 거기 지금 그리고 \
     강한 약한 빨강 파랑 초록 하양 검정 노랑",
    // Chinese, in both scripts.
    "我 咱 咱们 咱們 你 您 他 她 它 们 們 自己 本人 大家 所有 所有人 全部 全体 全體 全员 全員 每 \
     每个 每個 每人 每位 人人 各 各自 谁 誰 某人 某 任何 任何人 别人 別人 其他 其他人 其它 其余 其餘 \
     另 另外 另一 剩下 剩余 剩餘 余下 两 兩 俩 倆 双方 雙方 一半 相同 同样 同樣 多 几 幾 房主 主持 \
     主持人 主人 主机 主機 管理员 管理員 队长 隊長 客人 嘉宾 嘉賓 来宾 來賓 访客 訪客 玩家 选手 選手 \
     参加者 參加者 人 人类 人類 真人 朋友 好友 对手 對手 敌人 敵人 敌方 敵方 队友 隊友 盟友 伙伴 夥伴 \
     搭档 搭檔 成员 成員 观众 觀眾 观战 觀戰 者 电脑 電腦 机器人 機器人 模型 程序 程式 内置 內建 队 隊 \
     队伍 隊伍 团队 團隊 方 边 邊 组 組 座位 座 席 位 位置 椅子 桌 桌子 牌桌 房间 房間 大厅 大廳 游戏 \
     遊戲 对局 對局 比赛 比賽 回合 轮 輪 局 顺序 順序 次序 套牌 牌组 牌組 牌库 牌庫 牌 卡 卡牌 卡片 \
     指挥官 指揮官 统帅 統帥 单挑 單挑 决斗 決鬥 生命 生命值 点 點 时钟 時鐘 时间 時間 再调度 再調度 \
     赛制 賽制 规则 規則 名 名字 名称 名稱 密码 密碼 列表 清单 清單 禁牌 禁 邀请 邀請 开始 開始 启动 \
     啟動 准备 準備 就绪 就緒 好 第 一 二 三 四 五 六 七 八 九 十 零 个 個 号 號 左 右 上 下 中 单数 \
     單數 双数 雙數 空 空位 空座 空席 新 的 了 吧 和 与 與 跟 及 或 在 把 将 將 给 給 让 讓 叫 是 不 没 \
     沒 有 无 無 请 請 坐 换 換 交换 交換 调换 調換 对调 對調 更改 更换 更換 改 改成 改为 改為 变 變 \
     设 設 设为 設為 移动 移動 移 加 添加 加入 移除 删除 刪除 去掉 踢 踢出 填 填满 填滿 随机 隨機 交替 \
     轮流 輪流 交错 交錯 平均 分配 都 也 只 就 到 从 從 再 还 還 这 這 那 这里 這裡 那里 那裡 现在 現在 \
     然后 然後 想 要 可以 能 应该 應該 强 強 弱 红 紅 蓝 藍 绿 綠 白 黑 黄 黃",
];

/// How a password is called in the interface's languages, by a part of the
/// sentence.
const PASSWORDS: &[&str] = &[
    "passw",
    "passwd",
    "pass word",
    "pass-word",
    "passcode",
    "passphrase",
    "pass phrase",
    "kennw",
    "losungswort",
    "geheimwort",
    "contraseñ",
    "contrasen",
    "mot de passe",
    "mots de passe",
    "mot-de-passe",
    "mots-de-passe",
    "motdepasse",
    "parola d'ordine",
    "parola d’ordine",
    "parole d'ordine",
    "parole d’ordine",
    "parola segreta",
    "parola chiave",
    "palavra-passe",
    "palavra passe",
    "senha",
    "парол",
    "パスワード",
    "パスコード",
    "合言葉",
    "合い言葉",
    "暗証",
    "暗号",
    "비밀번호",
    "비번",
    "패스워드",
    "암호",
    "코드",
    "コード",
    "密码",
    "密碼",
    "口令",
    "暗號",
    "代码",
    "代碼",
];

/// The same by a whole word: short ones stand inside too many others.
const PASSWORD_WORDS: &str = "pw pwd pswd psw pin pins code codes zugangscode mdp clave claves \
     código códigos codice codici código пин пинкод код кода коды";

/// Whether a sentence speaks of a password. Such a sentence is not sent: the
/// password might stand in it. A sentence that calls it something else is
/// not recognised, so this is a help to the host and no promise.
#[must_use]
pub fn speaks_of_a_password(words: &str) -> bool {
    let words = words.to_lowercase();
    PASSWORDS.iter().any(|part| words.contains(part))
        || words
            .split(|c: char| !c.is_alphanumeric())
            .map(|word| word.trim_end_matches(char::is_numeric))
            .any(|word| listed(PASSWORD_WORDS, word))
}

fn listed(list: &str, word: &str) -> bool {
    !word.is_empty() && list.split_ascii_whitespace().any(|known| known == word)
}

/// Whether a letter is of a writing that sets no spaces between words, or
/// hangs endings on them.
pub(super) const fn unspaced(c: char) -> bool {
    matches!(c,
        '\u{1100}'..='\u{11ff}'
        | '\u{3005}'..='\u{3007}'
        | '\u{3040}'..='\u{30ff}'
        | '\u{3400}'..='\u{9fff}'
        | '\u{ac00}'..='\u{d7af}'
        | '\u{f900}'..='\u{faff}'
        | '\u{ff66}'..='\u{ff9f}'
        | '\u{20000}'..='\u{3ffff}')
}

/// Without its accents, as many type it.
fn bare(word: &str) -> String {
    let mut plain = String::with_capacity(word.len());
    for c in word.chars() {
        if c == 'ß' {
            plain.push('s');
        }
        plain.push(match c {
            'à'..='å' => 'a',
            'ç' => 'c',
            'è'..='ë' => 'e',
            'ì'..='ï' => 'i',
            'ñ' => 'n',
            'ò'..='ö' | 'ø' => 'o',
            'ù'..='ü' => 'u',
            'ý' | 'ÿ' => 'y',
            'ё' => 'е',
            'ß' => 's',
            // What is left of an accent typed by itself.
            '\u{300}'..='\u{36f}' => continue,
            c => c,
        });
    }
    plain
}

/// What counts as an ordinary word for one host.
pub(super) struct Ordinary {
    /// The lists above.
    listed: BTreeSet<String>,
    /// What the interface says often.
    said: BTreeSet<String>,
    lang: Lang,
}

impl Ordinary {
    pub(super) fn of(lang: Lang) -> Self {
        let listed = WORDS
            .iter()
            .flat_map(|words| words.split_ascii_whitespace())
            .map(bare)
            .collect();
        let mut said = BTreeSet::new();
        for lang in [Lang::En, lang] {
            let mut often: BTreeMap<String, usize> = BTreeMap::new();
            for text in INTERFACE_TABLE.said(lang) {
                for word in text.split(|c: char| !c.is_alphanumeric()) {
                    if !word.is_empty() {
                        *often.entry(bare(&word.to_lowercase())).or_default() += 1;
                    }
                }
            }
            said.extend(
                often
                    .into_iter()
                    .filter(|(_, times)| *times >= OFTEN)
                    .map(|(word, _)| word),
            );
        }
        Self { listed, said, lang }
    }

    /// Whether a word, in lower case, is of the lists. Numbers on it and a
    /// plural do not make it a name.
    pub(super) fn listed(&self, word: &str) -> bool {
        let word = bare(word.trim_matches(char::is_numeric));
        word.chars().nth(1).is_none()
            || self.listed.contains(&word)
            || word
                .strip_suffix('s')
                .is_some_and(|one| self.listed.contains(one))
    }

    /// Whether a word of a sentence, in lower case, names nobody.
    pub(super) fn word(&self, word: &str) -> bool {
        let core = word.trim_matches(char::is_numeric);
        self.listed(core)
            || self.said.contains(&bare(core))
            || core.chars().all(unspaced) && self.pieces(core)
    }

    /// The same for a name in a writing without spaces.
    fn pieces(&self, name: &str) -> bool {
        fn made_of(name: &str, left: usize) -> bool {
            name.is_empty()
                || left > 0
                    && PIECES
                        .iter()
                        .flat_map(|pieces| pieces.split_ascii_whitespace())
                        .any(|piece| {
                            name.strip_prefix(piece)
                                .is_some_and(|rest| made_of(rest, left - 1))
                        })
        }
        made_of(name, 8)
            || matches!(self.lang, Lang::Ja | Lang::Ko | Lang::ZhHans | Lang::ZhHant)
                && INTERFACE_TABLE
                    .said(self.lang)
                    .filter(|text| text.contains(name))
                    .nth(OFTEN - 1)
                    .is_some()
    }
}
