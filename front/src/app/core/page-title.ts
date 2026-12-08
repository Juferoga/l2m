import { DOCUMENT } from '@angular/common';
import { Injectable, inject } from '@angular/core';
import { Title } from '@angular/platform-browser';
import { type RouterStateSnapshot, TitleStrategy } from '@angular/router';

export const SITE_NAME = 'Legacy2Modern';
export const SITE_URL = 'https://l2m.juferoga.pro';

export function pageTitle(page?: string): string {
  return page ? `${page} · ${SITE_NAME}` : SITE_NAME;
}

export function canonicalUrl(url: string): string {
  return SITE_URL + url.split(/[?#]/)[0];
}

@Injectable()
export class PageTitle extends TitleStrategy {
  private readonly title = inject(Title);
  private readonly document = inject(DOCUMENT);

  override updateTitle(snapshot: RouterStateSnapshot): void {
    this.title.setTitle(pageTitle(this.buildTitle(snapshot)));
    this.document.querySelector('link[rel="canonical"]')?.setAttribute('href', canonicalUrl(snapshot.url));
  }
}
