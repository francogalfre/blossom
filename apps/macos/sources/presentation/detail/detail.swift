import Bridge
import SwiftUI

struct DetailView: View {
  let model: NotchModel
  let detail: SessionDetail
  @Environment(\.openURL) private var openURL

  var body: some View {
    VStack(spacing: 0) {
      VStack(alignment: .leading, spacing: ThemeSpacing.panelBlock) {
        header
        if let reason = detail.row.reason {
          Text(verbatim: reason)
            .font(ThemeTypography.body)
            .foregroundStyle(ThemeColors.textSecondary)
            .lineLimit(ThemeSizes.detailReasonLineLimit)
            .fixedSize(horizontal: false, vertical: true)
        }
        if detail.agentApplication != nil || !detail.context.isEmpty {
          ContextView(application: detail.agentApplication, labels: detail.context)
        }
        if let worktree = detail.worktree {
          Text("In the worktree \((worktree as NSString).abbreviatingWithTildeInPath)")
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeColors.textSecondary)
            .lineLimit(1)
            .truncationMode(.middle)
        }
        if let changes = detail.changes {
          ChangesTallyView(changes: changes)
        }
        if !detail.limits.isEmpty {
          DetailLimitsView(limits: detail.limits)
        }
        if !detail.row.stages.isEmpty {
          stages
        } else if !detail.steps.isEmpty {
          steps
        }
        if !detail.output.isEmpty {
          OutputView(lines: detail.output)
        }
      }
      .frame(maxWidth: .infinity, alignment: .leading)
      .padding(.top, ThemeSpacing.panelTop)
      .padding([.horizontal, .bottom], ThemeSpacing.panelEdge)
      FooterHintView(hint: "Opened from a row in peek") {
        Button {
          model.showSessions()
        } label: {
          HStack(spacing: ThemeSpacing.keycapMeaning) {
            KeycapView(key: "←", isOnPrimary: false)
            KeycapView(key: "esc", isOnPrimary: false)
            Text("back")
          }
          .contentShape(Rectangle())
        }
        if detail.canBeDismissed {
          Button {
            model.dismiss(detail)
          } label: {
            HStack(spacing: ThemeSpacing.keycapMeaning) {
              KeycapView(key: "⌫", isOnPrimary: false)
              Text("dismiss")
            }
            .contentShape(Rectangle())
          }
          .keyboardShortcut(.delete, modifiers: [])
        }
        if detail.canReply {
          Button {
            model.openReply(to: detail)
          } label: {
            HStack(spacing: ThemeSpacing.keycapMeaning) {
              KeycapView(key: "R", isOnPrimary: false)
              Image(systemName: ThemeSymbols.reply)
            }
            .contentShape(Rectangle())
          }
          .keyboardShortcut("r", modifiers: [])
          .help(Text("Reply"))
          .accessibilityLabel(Text("Reply"))
        }
        if detail.canJumpToTerminal {
          Button {
            model.jumpToTerminal(detail)
          } label: {
            HStack(spacing: ThemeSpacing.keycapMeaning) {
              KeycapView(key: "↩", isOnPrimary: false)
              Image(systemName: ThemeSymbols.terminal)
            }
            .contentShape(Rectangle())
          }
          .keyboardShortcut(.return, modifiers: [])
          .help(Text("Go to the terminal"))
          .accessibilityLabel(Text("Go to the terminal"))
        } else if detail.webAddress != nil {
          Button {
            model.openInBrowser(detail) { openURL($0) }
          } label: {
            HStack(spacing: ThemeSpacing.keycapMeaning) {
              KeycapView(key: "↩", isOnPrimary: false)
              Text("open")
            }
            .contentShape(Rectangle())
          }
          .keyboardShortcut(.return, modifiers: [])
          .accessibilityLabel(Text("Open in the browser"))
        }
      }
      .buttonStyle(.plain)
    }
  }

  private var header: some View {
    HStack(spacing: ThemeSpacing.headerItem) {
      TileView(tile: detail.agent, size: .header)
        .accessibilityHidden(true)
      VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
        detail.row.displayTitle
          .font(ThemeTypography.title)
          .foregroundStyle(ThemeColors.text)
        HStack(spacing: ThemeSpacing.keycapMeaning) {
          Text(verbatim: detail.agent.displayName)
          Text("·")
            .accessibilityHidden(true)
          status
        }
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeColors.textSecondary)
      }
      .lineLimit(1)
      Spacer(minLength: ThemeSpacing.headerItem)
      if detail.row.badge == nil {
        ElapsedView(beginning: detail.row.statusBeginning, rollsOnlyMinutes: false)
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
      }
    }
    .accessibilityElement(children: .combine)
    .accessibilityAddTraits(.isHeader)
  }

  private var stages: some View {
    let stages = detail.row.stages
    let currentIndex = detail.row.stage.map { Int($0.position) - 1 }

    return StepsView(
      count: stages.count,
      currentIndex: currentIndex,
      limit: ThemeSizes.detailStepsLimit
    ) { index in
      StageRowView(stage: stages[index], isCurrent: index == currentIndex)
    }
  }

  private var steps: some View {
    let steps = detail.steps

    return StepsView(
      count: steps.count,
      currentIndex: steps.firstIndex { $0.status == .working },
      limit: ThemeSizes.detailPlanLimit
    ) { index in
      StepRowView(step: steps[index], isCounting: detail.row.badge == nil)
    }
  }

  private var status: Text {
    switch detail.row.badge {
    case nil: Text("Working")
    case .needsYou: Text("Needs you")
    case .done: Text("Done")
    case .failed: Text("Failed")
    }
  }
}
