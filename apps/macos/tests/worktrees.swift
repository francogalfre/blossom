import AppKit
import Bridge
import Carbon.HIToolbox
import SwiftUI
import Testing

@testable import Platform
@testable import Presentation

@MainActor
struct WorktreeTests {
  static let offered = FolderInspection.offered(
    branch: "main", commit: "1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b", hasChanges: true,
    hasSubmodules: false)
  static let worktree = "/Users/you/blossom.worktrees/fix-the-tests"

  static func made(_ check: WorktreeCheck, isInUse: Bool = false) -> ShownMadeWorktree {
    ShownMadeWorktree(
      path: worktree, name: "fix-the-tests", branch: "blossom/fix-the-tests",
      repository: "blossom", check: check, isInUse: isInUse)
  }

  @Test func worksInIsDrawnOnlyForAFolderThatCanTakeANewWorktree() async throws {
    let bench = NewSessionBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(NewSessionBench.form())
    let plain = bench.height

    bench.update(NewSessionBench.form(inspection: .notARepository))
    try await bench.untilDrawn { bench.model.shownNewSession?.inspection == .notARepository }
    #expect(bench.height == plain)

    bench.update(NewSessionBench.form(inspection: .midway))
    let saysWhy = try await bench.untilDrawn { bench.height > plain }
    #expect(saysWhy)

    bench.update(NewSessionBench.form(inspection: Self.offered))
    let offers = try await bench.untilDrawn { bench.height > plain }
    #expect(offers)
    let folder = bench.height

    bench.model.choose(WorkPlace.newWorktree)
    #expect(bench.sent == [.chooseForNewSession(choice: .workPlace(place: .newWorktree))])
    bench.update(NewSessionBench.form(inspection: Self.offered, workPlace: .newWorktree))
    let namesIt = try await bench.untilDrawn { bench.height > folder }
    #expect(namesIt)
    #expect(bench.height <= ThemeSizes.canvas.height)
  }

  @Test func whatIsTypedProposesTheNameAndStartsInANewWorktree() async throws {
    let bench = NewSessionBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(NewSessionBench.form(inspection: Self.offered, workPlace: .newWorktree))
    let prompt = try #require(bench.editor)

    bench.type("Fix the tests")
    try await bench.until { bench.model.newSessionDraft == "Fix the tests" }
    #expect(bench.model.worktreeNaming?.name == "fix-the-tests")
    #expect(bench.panel.firstResponder === prompt)
    let field = try #require(bench.nameField)
    try await bench.untilDrawn { field.placeholderAttributedString?.string == "fix-the-tests" }

    bench.panel.makeFirstResponder(field)
    bench.type("--Release")
    try await bench.until { bench.model.worktreeNameDraft == "--Release" }
    #expect(bench.model.worktreeNaming?.branch == "blossom/release")
    bench.press(kVK_Return, "\r")
    try await bench.until { !bench.starts.isEmpty }

    #expect(
      bench.starts == [
        .act(
          intent: .start(
            agentIdentifier: "aurora", folder: NewSessionBench.blossom,
            approval: .askBeforeEdits, prompt: "Fix the tests", worktreeName: "--Release"))
      ])
  }

  @Test func aFailureToMakeTheWorktreeKeepsWhatWasTypedAndSaysWhy() async throws {
    let bench = NewSessionBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(
      NewSessionBench.form(folder: nil, inspection: Self.offered, workPlace: .newWorktree))

    bench.type("Fix the tests")
    bench.update(
      NewSessionBench.form(
        folder: nil, inspection: Self.offered, workPlace: .newWorktree, isMakingAWorktree: true))
    try await bench.untilDrawn { bench.model.shownNewSession?.isMakingAWorktree == true }
    let height = bench.height

    bench.update(
      NewSessionBench.form(
        folder: nil, inspection: Self.offered, workPlace: .newWorktree,
        worktreeFailure: .branchTaken(branch: "blossom/fix-the-tests")))
    let saysWhy = try await bench.untilDrawn { bench.height > height }

    #expect(saysWhy)
    #expect(bench.height <= ThemeSizes.canvas.height)
    #expect(bench.editor?.string == "Fix the tests")
    #expect(
      GitSentences.sentence(of: .branchTaken(branch: "blossom/fix-the-tests"))
        == "Not started: the branch blossom/fix-the-tests already exists. Choose another name.")
  }

  @Test func aWorktreeIsRemovedOnlyWhenTheCoreFindsNothingToLoseAndOnASecondPress() async throws {
    let bench = NewSessionBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(NewSessionBench.form(made: [Self.made(.kept(keeping: .changes))]))

    for kept in [
      Self.made(.kept(keeping: .changes)), Self.made(.kept(keeping: .commits(count: 2))),
      Self.made(.checking), Self.made(.removable, isInUse: true),
    ] {
      bench.model.remove(kept)
      bench.model.remove(kept)
    }
    #expect(bench.sent.isEmpty)

    let removable = Self.made(.removable)
    bench.update(NewSessionBench.form(made: [removable]))
    try await bench.untilDrawn { bench.model.shownNewSession?.made.first?.check == .removable }
    bench.model.remove(removable)
    #expect(bench.sent.isEmpty)
    #expect(bench.model.isRemovalAsked(of: removable))
    bench.model.remove(removable)

    #expect(bench.sent == [.removeWorktree(folder: Self.worktree)])
    #expect(
      MadeWorktreesView.state(of: Self.made(.kept(keeping: .commits(count: 2))))
        == "Kept: 2 commits only here")
  }

  @Test func choosingAMadeWorktreeMakesItTheFolderOfTheNextSession() async throws {
    let bench = NewSessionBench()
    defer { bench.panel.orderOut(nil) }
    let made = Self.made(.kept(keeping: .changes))
    try await bench.show(NewSessionBench.form(folder: nil, made: [made]))

    bench.model.choose(made)

    #expect(bench.sent == [.chooseForNewSession(choice: .folder(folder: Self.worktree))])
  }

  @Test func nothingIsChosenOrRemovedWhileThePanelPauses() async throws {
    let bench = NewSessionBench(answerPause: 60)
    defer { bench.panel.orderOut(nil) }
    let removable = Self.made(.removable)
    try await bench.show(NewSessionBench.form(inspection: Self.offered, made: [removable]))

    bench.model.choose(WorkPlace.newWorktree)
    bench.model.remove(removable)
    bench.model.remove(removable)

    #expect(bench.sent.isEmpty)
  }
}

extension NewSessionBench {
  var nameField: LineTextField? {
    Self.lineFields(in: panel.contentView).first
  }

  static func lineFields(in view: NSView?) -> [LineTextField] {
    guard let view else { return [] }
    return ([view as? LineTextField].compactMap { $0 })
      + view.subviews.flatMap { lineFields(in: $0) }
  }
}
