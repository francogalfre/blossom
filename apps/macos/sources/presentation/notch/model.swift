import AppKit
import Bridge
import CoreGraphics
import Foundation
import Observation

@MainActor
@Observable
public final class NotchModel {
  static let inboxSubject = "the inbox"
  static let newSessionSubject = "new session"
  private static let deletion = "\u{7f}"
  public var notchSize = CGSize.zero
  public var notchSideSpace: CGFloat = 0
  public var canBeSeen = true
  private var mode = Mode.idle
  private(set) var keepsTheKeysWhereThePanelWas = false
  private var ear = Ear(tiles: [], overflowCount: 0, badge: nil)
  private(set) var accent = Accent.bloom
  private(set) var playedCueNumber: UInt64?
  private(set) var heldBackApprovalCount = 0
  private(set) var isEarPointedAt = false
  private var hasPointerRested = false
  private var playedTapNumber: UInt64?
  private var plugins: [Plugin] = []
  private(set) var indicatorRound: UInt64 = 0
  private var descriptionReading = DescriptionReading()
  private var draft: AnswerDraft?
  private var inboxArrangement: [InboxSubject]?
  private(set) var nameDraft = ""
  private var stopAskedSessionIdentifier: String?
  private var stopAskedInstant = -TimeInterval.infinity
  private var renamedSessionIdentifier: String?
  private(set) var newSessionDraft = ""
  private(set) var worktreeNameDraft = ""
  private var removalAskedPath: String?
  private var removalAskedInstant = -TimeInterval.infinity
  private(set) var isChoosingAFolder = false
  public var folderChooser: (any FolderChooser)?
  private let isArmed: (String) -> Bool
  private let canAnswer: (String) -> Bool
  private let canBeChosen: (String) -> Bool
  private let send: (Intent) -> Void
  private let report: (Signal) -> Void
  private let play: (Cue) -> Void
  private let showSettings: () -> Void
  let bringOwnAgent: () -> Void
  let useAnotherShortcut: () -> Void
  private let terminate: () -> Void
  private let uptime: () -> TimeInterval

  public init(
    isArmed: @escaping (String) -> Bool,
    canAnswer: @escaping (String) -> Bool,
    canBeChosen: @escaping (String) -> Bool,
    send: @escaping (Intent) -> Void,
    report: @escaping (Signal) -> Void,
    play: @escaping (Cue) -> Void,
    showSettings: @escaping () -> Void,
    bringOwnAgent: @escaping () -> Void,
    useAnotherShortcut: @escaping () -> Void,
    terminate: @escaping () -> Void,
    uptime: @escaping () -> TimeInterval = { ProcessInfo.processInfo.systemUptime }
  ) {
    self.isArmed = isArmed
    self.canAnswer = canAnswer
    self.canBeChosen = canBeChosen
    self.send = send
    self.report = report
    self.play = play
    self.showSettings = showSettings
    self.bringOwnAgent = bringOwnAgent
    self.useAnotherShortcut = useAnotherShortcut
    self.terminate = terminate
    self.uptime = uptime
  }

  var isHidden: Bool {
    mode == .hidden
  }

  var visibleEar: Ear? {
    isHidden || ear.tiles.isEmpty ? nil : ear
  }

  var shownRequest: ShownRequest? {
    guard case .panel(.request(let request)) = mode else { return nil }
    return request
  }

  var shownInbox: Inbox? {
    guard case .panel(.inbox(let inbox)) = mode else { return nil }
    return inbox
  }

  var inboxSubject: String? {
    shownInbox.map { _ in Self.inboxSubject }
  }

  var shownToast: Toast? {
    guard case .toast(let toast) = mode else { return nil }
    return toast
  }

  var shownPeek: Peek? {
    guard case .panel(.peek(let peek)) = mode else { return nil }
    return peek
  }

  var shownLive: LiveSession? {
    guard case .live(let session) = mode else { return nil }
    return session
  }

  var liveSideLimit: CGFloat {
    min(
      notchSideSpace * ThemeSizes.liveSideShare,
      (ThemeSizes.canvas.width - notchSize.width) / 2
    )
  }

  var shownMenu: EarMenu? {
    guard case .panel(.menu(let menu)) = mode else { return nil }
    return menu
  }

  var menuWidth: CGFloat {
    min(ThemeSizes.menuWidth, (ThemeSizes.canvas.width - notchSize.width) / 2)
  }

  var shownCommandBar: CommandBar? {
    guard case .command(let bar) = mode else { return nil }
    return bar
  }

  var shownDetail: SessionDetail? {
    guard case .panel(.detail(let detail)) = mode else { return nil }
    return detail
  }

  var shownReply: ShownReply? {
    guard case .panel(.reply(let reply)) = mode else { return nil }
    return reply
  }

  var isWritingAReply: Bool {
    shownReply?.canReply == true
  }

  var replySubject: String? {
    shownReply.map(subject(of:))
  }

  var shownNewSession: ShownNewSession? {
    guard case .panel(.newSession(let form)) = mode else { return nil }
    return form
  }

  var isWritingANewSession: Bool {
    shownNewSession != nil && !isChoosingAFolder
  }

  var newSessionSubject: String? {
    shownNewSession.map { _ in Self.newSessionSubject }
  }

  var shownIntroduction: Introduction? {
    guard case .panel(.introduction(let introduction)) = mode else { return nil }
    return introduction
  }

  var shownPluginPanel: PluginPanel? {
    guard case .panel(.plugin(let panel)) = mode else { return nil }
    return panel
  }

  var indicatingPlugins: [Plugin] {
    plugins.filter { $0.indicator != nil }
  }

  var pluginPanelSubject: String? {
    shownPluginPanel.map { subject(of: $0) }
  }

  var introductionSubject: String? {
    shownIntroduction.map { "introduction \($0.position)" }
  }

  var shapeWidth: CGFloat? {
    guard let width = form.width, let introduction = shownIntroduction else { return form.width }
    let caption = NSAttributedString(
      string: IntroductionView.caption(of: introduction),
      attributes: [.font: ThemeTypography.captionMeasure]
    )
    let side = ThemeSpacing.panelEdge + caption.size().width.rounded(.up)
    return max(width, notchSize.width + 2 * side)
  }

  var form: ShellForm {
    switch mode {
    case .hidden, .idle: .ear
    case .command: .command
    case .live: .live
    case .toast: .toast
    case .panel(.menu): .menu
    case .panel: .panel
    }
  }

  public func show(_ snapshot: Snapshot) {
    mode = snapshot.mode
    pauseWhenTheInboxMoves()
    if shownNewSession == nil, !newSessionDraft.isEmpty || !worktreeNameDraft.isEmpty {
      newSessionDraft = ""
      worktreeNameDraft = ""
    }
    let renaming = shownPeek?.renaming
    if renaming?.sessionIdentifier != renamedSessionIdentifier {
      renamedSessionIdentifier = renaming?.sessionIdentifier
      nameDraft = renaming?.title ?? ""
    }
    keepsTheKeysWhereThePanelWas = snapshot.keepsTheKeysWhereThePanelWas
    ear = snapshot.ear
    accent = snapshot.preferences.accent
    if snapshot.plugins != plugins {
      plugins = snapshot.plugins
    }
    if snapshot.pluginIndicatorRound != indicatorRound {
      indicatorRound = snapshot.pluginIndicatorRound
    }
    if let cue = snapshot.cue, cue.number != playedCueNumber {
      playedCueNumber = cue.number
      play(cue)
    }
    if let tap = snapshot.tap, tap.number != playedTapNumber {
      playedTapNumber = tap.number
      play(tap)
    }
  }

  public func pointerEngaged() {
    isEarPointedAt = true
    hasPointerRested = false
    send(.engagePointer)
  }

  public func pointerRested() {
    hasPointerRested = true
    send(.restPointer)
  }

  public func pointerLeft() {
    isEarPointedAt = false
    send(.movePointerAway)
  }

  func earPointingEnded() {
    if !hasPointerRested {
      isEarPointedAt = false
    }
  }

  var isRenaming: Bool {
    shownPeek?.renaming != nil
  }

  var peekGrouping: PeekGrouping {
    switch shownPeek?.listing {
    case .projects: .project
    case .agents, nil: .agent
    }
  }

  func open(_ row: SessionRow) {
    saveName()
    send(.openSession(sessionIdentifier: row.identifier))
  }

  func toggle(_ project: ProjectRow) {
    saveName()
    send(.toggleProject(project: project.summary.project))
  }

  func toggle(_ project: PeekProject) {
    saveName()
    send(.toggleFoldedProject(name: project.name))
  }

  func group(by grouping: PeekGrouping) {
    guard grouping != peekGrouping else { return }
    send(.changePreference(change: .peekGrouping(peekGrouping: grouping)))
  }

  func beginRenaming() {
    send(.beginRenaming)
  }

  func typeName(_ name: String) {
    nameDraft = name
  }

  func saveName() {
    guard let renaming = shownPeek?.renaming else { return }
    send(.renameSession(sessionIdentifier: renaming.sessionIdentifier, title: nameDraft))
  }

  public func keyboardLost() {
    closeCommandBar()
    saveName()
    if shownReply != nil {
      send(.closeReply)
    }
    if shownNewSession != nil, !isChoosingAFolder {
      send(.closeNewSession)
    }
    if let request = shownRequest?.request {
      leaveTyping(in: request)
    }
  }

  var isTypingAnAnswer: Bool {
    shownRequest.map { draft(of: $0.request).isTyping } ?? false
  }

  func chooseSelectedRow() {
    send(.chooseSelectedRow)
  }

  public func secondaryPressed() {
    send(.openMenu)
  }

  func closeMenu() {
    send(.closeMenu)
  }

  func openSettings() {
    showSettings()
  }

  func dismissFinishedSessions() {
    send(.dismissFinishedSessions)
  }

  func hideUntilNeeded(_ hidesUntilNeeded: Bool) {
    send(.changePreference(change: .hidesUntilNeeded(hidesUntilNeeded: hidesUntilNeeded)))
  }

  func quit() {
    terminate()
  }

  func showSessions() {
    send(.showSessions)
  }

  public func goBack() -> Bool {
    guard shownCommandBar == nil, shownReply == nil, shownNewSession == nil, !isRenaming,
      !isTypingAnAnswer
    else {
      return false
    }
    if let request = shownRequest?.request, previousQuestion(of: request) {
      return true
    }
    showSessions()
    return true
  }

  public func stepBack() {
    if let request = shownRequest?.request {
      if draft(of: request).isTyping {
        leaveTyping(in: request)
        return
      }
      if previousQuestion(of: request) {
        return
      }
    }
    send(.stepBack)
  }

  func dismiss(_ detail: SessionDetail) {
    guard canAnswer(detail.row.identifier) else { return }
    send(.dismissSession(sessionIdentifier: detail.row.identifier))
  }

  func jumpToTerminal(_ detail: SessionDetail) {
    guard detail.canJumpToTerminal, canAnswer(detail.row.identifier) else { return }
    send(.jumpToTerminal(sessionIdentifier: detail.row.identifier))
  }

  func openInBrowser(_ detail: SessionDetail, with open: (URL) -> Void) {
    guard canAnswer(detail.row.identifier),
      let address = detail.webAddress.flatMap(URL.init(string:))
    else {
      return
    }
    open(address)
  }

  func selectNextRow() {
    send(.selectNextRow)
  }

  func selectPreviousRow() {
    send(.selectPreviousRow)
  }

  func answer(_ request: PendingRequest, with optionIdentifier: String) {
    guard canAnswer(request.identifier) else { return }
    send(
      .resolveRequest(
        requestIdentifier: request.identifier,
        optionIdentifier: optionIdentifier
      )
    )
  }

  func answer(_ request: PendingRequest, with option: PermissionOption) {
    if option.takesNote {
      openNote(of: request, for: option)
    } else {
      answer(request, with: option.identifier)
    }
  }

  public func press(_ keystroke: Keystroke) -> Bool {
    if shownInbox != nil, Self.deletion == keystroke.typed, !keystroke.holdsAnotherModifier {
      putAsideTheSelectedRow()
      return true
    }
    if let reply = shownReply, keystroke.holdsAnotherModifier, keystroke.typed == "." {
      stop(reply)
      return true
    }
    guard let key = answerKey(keystroke: keystroke) else { return false }
    if shownInbox != nil {
      return pressInInbox(key)
    }
    if shownPeek != nil {
      return pressInPeek(key)
    }
    guard let request = shownRequest?.request, !draft(of: request).isTyping else { return false }
    switch request.kind {
    case .permission(_, let options, _):
      guard let option = options.first(where: { $0.key == key }) else { return false }
      guard !option.isApproval || letsKeysApprove(request) else {
        heldBackApprovalCount += 1
        return true
      }
      answer(request, with: option)
    case .question(let questions):
      guard let question = self.question(of: request, in: questions) else { return false }
      guard draft(of: request).hasPaused(at: uptime()) else {
        return true
      }
      if key == question.typingKey {
        startTyping(in: request)
      } else if let option = question.options.first(where: { $0.key == key }) {
        choose(option, in: request)
      } else {
        return false
      }
    }
    return true
  }

  func draft(of request: PendingRequest) -> AnswerDraft {
    if let draft, draft.requestIdentifier == request.identifier {
      return draft
    }
    return AnswerDraft(requestIdentifier: request.identifier)
  }

  func question(of request: PendingRequest, in questions: [AskedQuestion]) -> AskedQuestion? {
    let step = draft(of: request).step(of: questions)
    return questions.indices.contains(step) ? questions[step] : nil
  }

  func openNote(of request: PendingRequest, for option: PermissionOption) {
    guard canAnswer(request.identifier) else { return }
    change(request) { draft in
      draft.notedOptionIdentifier = option.identifier
      draft.isTyping = true
    }
  }

  func type(_ text: String, in request: PendingRequest) {
    change(request) { $0.typedText = text }
  }

  func resolveWithNote(_ request: PendingRequest) -> Bool {
    let noted = draft(of: request)
    let note = noted.typedText
    guard let option = noted.notedOptionIdentifier, canBeSent(typed: note) else {
      return false
    }
    if canAnswer(request.identifier) {
      send(
        .resolveRequestWithNote(
          requestIdentifier: request.identifier,
          optionIdentifier: option,
          note: note
        )
      )
    }
    return true
  }

  func choose(_ option: QuestionOption, in request: PendingRequest) {
    record(.chosen(optionIdentifier: option.identifier), in: request)
  }

  func recordTypedAnswer(in request: PendingRequest) -> Bool {
    let text = draft(of: request).typedText
    guard canBeSent(typed: text) else { return false }
    record(.typed(text: text), in: request)
    return true
  }

  func previousQuestion(of request: PendingRequest) -> Bool {
    guard !draft(of: request).answers.isEmpty else { return false }
    change(request) { draft in
      draft.answers.removeLast()
      draft.isTyping = false
      draft.typedText = ""
      draft.changedAt = uptime()
    }
    return true
  }

  func startTyping(in request: PendingRequest) {
    guard !draft(of: request).isTyping, canAnswer(request.identifier) else { return }
    guard draft(of: request).hasPaused(at: uptime()) else { return }
    change(request) { $0.isTyping = true }
  }

  func leaveTyping(in request: PendingRequest) {
    guard draft(of: request).isTyping else { return }
    change(request) { draft in
      draft.isTyping = false
      draft.notedOptionIdentifier = nil
      draft.typedText = ""
    }
  }

  private func pressInPeek(_ key: AnswerKey) -> Bool {
    guard !isRenaming, !key.holdsShift else { return false }
    switch key.character {
    case "r":
      beginRenaming()
    case "g":
      group(by: peekGrouping == .agent ? .project : .agent)
    case "n" where shownPeek?.offersANewSession == true:
      send(.openNewSession)
    default:
      return false
    }
    return true
  }

  func measureDescription(
    of request: PendingRequest,
    contentHeight: CGFloat,
    visibleHeight: CGFloat,
    contentBottom: CGFloat
  ) {
    guard shownRequest?.request.identifier == request.identifier else { return }
    var reading = descriptionReading
    reading.measure(
      request.identifier,
      contentHeight: contentHeight,
      visibleHeight: visibleHeight,
      contentBottom: contentBottom
    )
    if reading != descriptionReading {
      descriptionReading = reading
    }
  }

  func letsKeysApprove(_ request: PendingRequest) -> Bool {
    descriptionReading.letsKeysApprove(request.identifier)
  }

  func asksToScroll(_ request: PendingRequest) -> Bool {
    descriptionReading.asksToScroll(request.identifier)
  }

  func showNextRequest(after request: PendingRequest) {
    guard isArmed(request.identifier) else { return }
    send(.showNextRequest(requestIdentifier: request.identifier))
  }

  func putOff() {
    send(.putOffRequest)
  }

  func continueIntroduction(isChosenWithVoiceOver: Bool = false) {
    guard mayAct(onIntroduction: isChosenWithVoiceOver) else { return }
    send(.continueIntroduction)
  }

  func closeIntroduction() {
    send(.closeIntroduction)
  }

  func mark(_ agent: IntroducedAgent, isMarked: Bool, isChosenWithVoiceOver: Bool = false) {
    guard mayAct(onIntroduction: isChosenWithVoiceOver) else { return }
    send(.manageConnection(intent: .mark(adapter: agent.adapter, isMarked: isMarked)))
  }

  private func mayAct(onIntroduction isChosenWithVoiceOver: Bool) -> Bool {
    guard let subject = introductionSubject else { return false }
    return isChosenWithVoiceOver ? canBeChosen(subject) : canAnswer(subject)
  }

  func press(_ button: PluginButton, in panel: PluginPanel) {
    guard canAnswer(subject(of: panel)) else { return }
    send(
      .managePlugin(
        intent: .runCommand(
          pluginIdentifier: panel.pluginIdentifier,
          commandIdentifier: button.commandIdentifier
        )
      )
    )
  }

  func open(_ link: PluginLink, in panel: PluginPanel, with open: (URL) -> Void) {
    guard canAnswer(subject(of: panel)), let address = URL(string: link.address) else { return }
    open(address)
  }

  func hasAPanel(_ plugin: Plugin) -> Bool {
    guard case .loaded(let description) = plugin.status else { return false }
    return description.contributions.hasPanel
  }

  func openPanel(of plugin: Plugin) {
    send(.managePlugin(intent: .openPanel(pluginIdentifier: plugin.identifier)))
  }

  func indicatorsAged(_ round: UInt64) {
    report(.pluginIndicatorsAged(round: round))
  }

  func subject(of panel: PluginPanel) -> String {
    "plugin \(panel.pluginIdentifier)"
  }

  func closePluginPanel() {
    send(.managePlugin(intent: .closePanel))
  }

  public func toggleCommandBar() {
    send(.toggleCommandBar)
  }

  func search(_ query: String) {
    send(.searchCommands(query: query))
  }

  func selectNextCommand() {
    send(.selectNextCommand)
  }

  func selectPreviousCommand() {
    send(.selectPreviousCommand)
  }

  func runSelectedCommand() {
    let results = shownCommandBar?.groups.flatMap(\.results) ?? []
    if let selected = results.first(where: \.isSelected) {
      run(selected.command)
    }
  }

  func run(_ command: Command) {
    let results = shownCommandBar?.groups.flatMap(\.results) ?? []
    guard results.contains(where: { $0.command == command }) else { return }
    send(.runCommand(command: command))
    switch command {
    case .openSettings: showSettings()
    case .quit: terminate()
    case .openInbox, .showRequest, .openSession, .toggleProject, .askPlugin, .openPluginPanel,
      .newSession, .dismissFinishedSessions, .hideUntilNeeded:
      break
    }
  }

  public func closeCommandBar() {
    send(.closeCommandBar)
  }

  func openReply(to detail: SessionDetail) {
    guard detail.canReply, canAnswer(detail.row.identifier) else { return }
    send(.openReply(sessionIdentifier: detail.row.identifier))
  }

  func openReply(from toast: Toast) {
    guard let sessionIdentifier = toast.replySessionIdentifier else { return }
    send(.openReply(sessionIdentifier: sessionIdentifier))
  }

  func submit(_ text: String, to reply: ShownReply) -> ReplyOutcome {
    let outcome = outcome(of: text, in: reply)
    if outcome == .sent {
      send(.act(intent: .reply(sessionIdentifier: reply.detail.row.identifier, prompt: text)))
    }
    return outcome
  }

  func interrupt(with text: String, in reply: ShownReply) -> ReplyOutcome {
    guard reply.canInterrupt else { return .paused }
    let outcome = outcome(of: text, in: reply)
    if outcome == .sent {
      let sessionIdentifier = reply.detail.row.identifier
      send(.act(intent: .cancel(sessionIdentifier: sessionIdentifier)))
      send(.act(intent: .reply(sessionIdentifier: sessionIdentifier, prompt: text)))
    }
    return outcome
  }

  func isStopAsked(in reply: ShownReply) -> Bool {
    stopAskedSessionIdentifier == reply.detail.row.identifier
  }

  func stop(_ reply: ShownReply) {
    guard reply.canInterrupt, answers(reply) else { return }
    let instant = uptime()
    let sessionIdentifier = reply.detail.row.identifier
    if isStopAsked(in: reply), instant - stopAskedInstant < ThemeMotion.stopConfirmation {
      stopAskedSessionIdentifier = nil
      send(.act(intent: .cancel(sessionIdentifier: sessionIdentifier)))
    } else {
      stopAskedSessionIdentifier = sessionIdentifier
      stopAskedInstant = instant
    }
  }

  func forgetStop() {
    stopAskedSessionIdentifier = nil
  }

  func jumpToTerminal(from reply: ShownReply) {
    guard reply.detail.canJumpToTerminal, answers(reply) else { return }
    send(.jumpToTerminal(sessionIdentifier: reply.detail.row.identifier))
  }

  func unqueue(_ prompt: String, in reply: ShownReply) {
    guard answers(reply) else { return }
    send(.act(intent: .unqueue(sessionIdentifier: reply.detail.row.identifier, prompt: prompt)))
  }

  func typeNewSession(_ text: String) {
    newSessionDraft = text
  }

  func startNewSession() -> NewSessionOutcome {
    guard let form = shownNewSession, !form.isStarting, canAnswer(Self.newSessionSubject) else {
      return .paused
    }
    guard canBePrompted(typed: newSessionDraft) else { return .unwritten }
    guard let agent = form.agents.first(where: \.isChosen) else { return .agentless }
    guard let folder = form.folders.first(where: \.isChosen) else { return .folderless }
    send(
      .act(
        intent: .start(
          agentIdentifier: agent.tile.identifier,
          folder: folder.path,
          approval: form.approval,
          prompt: newSessionDraft,
          worktreeName: worktreeNameDraft
        )
      )
    )
    return .sent
  }

  func choose(_ agent: OfferedAgent) {
    guard canAnswer(Self.newSessionSubject) else { return }
    send(.chooseForNewSession(choice: .agent(agentIdentifier: agent.tile.identifier)))
  }

  func choose(_ folder: OfferedFolder) {
    guard canAnswer(Self.newSessionSubject) else { return }
    send(.chooseForNewSession(choice: .folder(folder: folder.path)))
  }

  func choose(_ approval: Approval) {
    guard canAnswer(Self.newSessionSubject) else { return }
    send(.chooseForNewSession(choice: .approval(approval: approval)))
  }

  func choose(_ place: WorkPlace) {
    guard canAnswer(Self.newSessionSubject) else { return }
    send(.chooseForNewSession(choice: .workPlace(place: place)))
  }

  func choose(_ made: ShownMadeWorktree) {
    guard canAnswer(Self.newSessionSubject) else { return }
    send(.chooseForNewSession(choice: .folder(folder: made.path)))
  }

  func typeWorktreeName(_ text: String) {
    worktreeNameDraft = text
  }

  var worktreeNaming: WorktreeNaming? {
    Bridge.worktreeNaming(prompt: newSessionDraft, typed: worktreeNameDraft)
  }

  func isRemovalAsked(of made: ShownMadeWorktree) -> Bool {
    removalAskedPath == made.path
  }

  func remove(_ made: ShownMadeWorktree) {
    guard case .removable = made.check, !made.isInUse, canAnswer(Self.newSessionSubject) else {
      return
    }
    let instant = uptime()
    if isRemovalAsked(of: made), instant - removalAskedInstant < ThemeMotion.stopConfirmation {
      removalAskedPath = nil
      send(.removeWorktree(folder: made.path))
    } else {
      removalAskedPath = made.path
      removalAskedInstant = instant
    }
  }

  func forgetRemoval() {
    removalAskedPath = nil
  }

  func forget(_ folder: OfferedFolder) {
    guard folder.isRemembered, canAnswer(Self.newSessionSubject) else { return }
    send(.act(intent: .forget(folder: folder.path)))
  }

  func chooseAnotherFolder() {
    guard let folderChooser, !isChoosingAFolder, canAnswer(Self.newSessionSubject) else { return }
    isChoosingAFolder = true
    folderChooser.chooseFolder { [weak self] path in
      guard let self else { return }
      isChoosingAFolder = false
      if let path, shownNewSession != nil {
        send(.chooseForNewSession(choice: .folder(folder: path)))
      }
    }
  }

  func toastHeld(_ toast: Toast) {
    report(.toastElapsed(toastIdentifier: toast.identifier))
  }

  public func pointerOverToastChanged(_ isOver: Bool) {
    report(.pointerOverToastChanged(isOver: isOver))
  }

  func cueHeld(_ number: UInt64) {
    report(.cueElapsed(number: number))
  }

  func openInbox() {
    send(.openInbox)
  }

  func choose(_ row: InboxRow) {
    if row.isSelected {
      chooseSelectedRow()
    } else {
      send(.selectInboxRow(subject: row.subject))
    }
  }

  func putAsideTheSelectedRow() {
    guard let row = shownInbox?.rows.first(where: \.isSelected) else { return }
    send(.putAside(subject: row.subject))
  }

  func answerInPlace(_ request: PendingRequest, with optionIdentifier: String) {
    guard mayAnswerInPlace(request) else { return }
    send(.resolveRequest(requestIdentifier: request.identifier, optionIdentifier: optionIdentifier))
  }

  func answerInPlace(_ request: PendingRequest, choosing option: QuestionOption) {
    guard mayAnswerInPlace(request) else { return }
    send(
      .answerQuestions(
        requestIdentifier: request.identifier,
        answers: [.chosen(optionIdentifier: option.identifier)]
      )
    )
  }

  private var selectedInboxRequest: PendingRequest? {
    guard case .request(let request, true)? = shownInbox?.rows.first(where: \.isSelected)?.matter
    else {
      return nil
    }
    return request
  }

  private func mayAnswerInPlace(_ request: PendingRequest) -> Bool {
    let instant = uptime()
    return selectedInboxRequest?.identifier == request.identifier
      && canAnswer(Self.inboxSubject) && draft(of: request).hasPaused(at: instant)
  }

  private func pressInInbox(_ key: AnswerKey) -> Bool {
    guard let request = selectedInboxRequest else { return false }
    switch request.kind {
    case .permission(_, let options, _):
      guard let option = options.first(where: { $0.key == key }) else { return false }
      answerInPlace(request, with: option.identifier)
    case .question(let questions):
      guard let option = questions.first?.options.first(where: { $0.key == key }) else {
        return false
      }
      answerInPlace(request, choosing: option)
    }
    return true
  }

  private func pauseWhenTheInboxMoves() {
    let arrangement = shownInbox.map { inbox in
      inbox.rows.map(\.subject) + inbox.rows.filter(\.isSelected).map(\.subject)
    }
    guard arrangement != inboxArrangement else { return }
    inboxArrangement = arrangement
    if let request = selectedInboxRequest {
      change(request) { $0.changedAt = uptime() }
    }
  }

  private func answers(_ reply: ShownReply) -> Bool {
    canAnswer(subject(of: reply))
  }

  private func subject(of reply: ShownReply) -> String {
    "reply \(reply.detail.row.identifier)"
  }

  private func outcome(of text: String, in reply: ShownReply) -> ReplyOutcome {
    guard reply.canReply, answers(reply) else { return .paused }
    guard canBePrompted(typed: text) else { return .unwritten }
    guard reply.hasRoomInTheQueue else { return .full }
    return .sent
  }

  private func record(_ answer: QuestionAnswer, in request: PendingRequest) {
    guard case .question(let questions) = request.kind, canAnswer(request.identifier) else {
      return
    }
    let instant = uptime()
    var recorded = draft(of: request)
    guard recorded.hasPaused(at: instant), recorded.answers.count < questions.count else { return }
    recorded.answers.append(answer)
    recorded.isTyping = false
    recorded.typedText = ""
    recorded.changedAt = instant
    draft = recorded
    if recorded.answers.count == questions.count {
      send(.answerQuestions(requestIdentifier: request.identifier, answers: recorded.answers))
    }
  }

  private func change(_ request: PendingRequest, _ change: (inout AnswerDraft) -> Void) {
    var changed = draft(of: request)
    change(&changed)
    draft = changed
  }
}
