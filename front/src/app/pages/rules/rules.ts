import { ChangeDetectionStrategy, Component, ElementRef, afterRenderEffect, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { MatButtonModule } from '@angular/material/button';
import { MatButtonToggleModule } from '@angular/material/button-toggle';
import { MatIconModule } from '@angular/material/icon';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { Analytics } from '../../core/analytics';
import { Api } from '../../core/api';
import { describeError } from '../../core/errors';
import { type RuleInfo, SOURCE_LANGUAGES, type SourceLanguage, TARGET_LANGUAGES, type TargetLanguage, languageLabel, statusLabel } from '../../core/models';
import { CodeEditor } from '../../shared/code-editor';

function matches(rule: RuleInfo, query: string): boolean {
  return [rule.id, rule.title, rule.description].some((text) => text.toLowerCase().includes(query));
}

@Component({
  selector: 'mg-rules',
  imports: [FormsModule, MatButtonModule, MatButtonToggleModule, MatIconModule, MatProgressBarModule, CodeEditor],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './rules.html',
  styleUrl: './rules.scss',
})
export class Rules {
  protected readonly catalog = inject(Api).rules();
  private readonly analytics = inject(Analytics);
  protected readonly sources = SOURCE_LANGUAGES;
  protected readonly targets = TARGET_LANGUAGES;
  protected readonly statusLabel = statusLabel;
  protected readonly label = languageLabel;

  readonly regla = input<string>();
  readonly source = signal<SourceLanguage | null>(null);
  readonly query = signal('');
  readonly selectedId = linkedSignal<string | null>(() => this.regla() ?? null);
  readonly target = signal<TargetLanguage>('java');

  protected readonly error = computed(() => {
    const error = this.catalog.error();
    return error ? describeError(error) : null;
  });
  readonly rules = computed(() => {
    const source = this.source();
    const query = this.query().trim().toLowerCase();
    const rules = this.catalog.hasValue() ? this.catalog.value().rules : [];
    return rules.filter((rule) => (!source || rule.sourceLanguage === source) && (!query || matches(rule, query)));
  });
  readonly selected = computed(() => this.rules().find((rule) => rule.id === this.selectedId()) ?? this.rules()[0] ?? null);
  readonly warnings = computed(() => {
    const source = this.source();
    const warnings = this.catalog.hasValue() ? this.catalog.value().warnings : [];
    return source ? warnings.filter((warning) => warning.sourceLanguage === source) : warnings;
  });

  constructor() {
    const host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
    afterRenderEffect(() => {
      if (!this.selected()) return;
      const item = host.querySelector<HTMLElement>('.item.active');
      const list = item?.closest('ul');
      if (!item || !list) return;
      const box = item.getBoundingClientRect();
      const frame = list.getBoundingClientRect();
      if (box.top < frame.top || box.bottom > frame.bottom) list.scrollTop += box.top - frame.top - (frame.height - box.height) / 2;
    });
  }

  protected select(rule: RuleInfo): void {
    if (rule.id === this.selected()?.id) return;
    this.selectedId.set(rule.id);
    this.analytics.event(`regla/ver/${rule.sourceLanguage}`);
  }
}
