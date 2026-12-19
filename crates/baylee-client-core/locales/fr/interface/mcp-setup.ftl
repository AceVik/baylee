McpSetupTitle = Configurer MCP
McpSetupConnect = Connecter l’agent
McpSetupShell = Ouvrez un terminal dans le dossier du projet et exécutez cette commande. Ouvrez ensuite une nouvelle session avec cet agent.
McpSetupPowerShell = Ouvrez PowerShell dans le dossier du projet et exécutez cette commande. Ouvrez ensuite une nouvelle session avec cet agent.
McpSetupJson = Ajoutez ce serveur à la configuration MCP de votre agent. Conservez les serveurs existants et rechargez la configuration.
McpSetupStdio = Choisissez stdio comme transport MCP. L’agent lance cette commande dans un processus et communique via son entrée et sa sortie standard.
McpSetupBrief = Envoyer les consignes de jeu
McpSetupChat = Envoyez ces consignes dans le chat de l’agent. Limitez l’accès de chaque session à sa propre place.
McpSetupCopyPrompt = Copier les consignes
McpSetupVerify = Vérifier la demande
McpSetupWait = La demande s’affichera ici dès que l’agent appellera seat_ready. N’approuvez que votre propre agent.
McpSetupApproved = Accès accordé. L’agent peut choisir son deck et se déclarer prêt.
McpSetupDone = Cette place est prête. Fermez la fenêtre et lancez la partie dès que tout le monde est prêt.
McpSetupRetry = Redémarrez la session et renvoyez les consignes. Vérifiez la configuration du serveur si nécessaire.
McpSetupNoPath = Le chemin complet de l’application est indisponible. Relancez l’application de bureau installée.
McpSetupPrompt = Utilise seulement { $server }. Appelle seat_ready avec setup_only=true. Après accord, choisis un nom créatif via seat_profile. Si seat_setup indique deck_locked=true, garde le deck. Sinon privilégie ton propre deck légal de puissance moyenne via seat_deck_set(name, document). Modèle visible autorisé. Vérifie via seat_setup, corrige puis appelle seat_ready(). Joue via seat_next et seat_submit jusqu’à la fin ou la révocation.
