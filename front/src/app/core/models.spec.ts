import { ownerLabel } from './models';

describe('ownerLabel', () => {
  it('names the viewer as tú', () => {
    expect(ownerLabel({ owner: 'an•••@ex•••.com', ownerName: 'Ana', ownerSelf: true })).toBe('tú');
  });

  it('prefers the display name over the masked email', () => {
    expect(ownerLabel({ owner: 'an•••@ex•••.com', ownerName: 'Ana', ownerSelf: false })).toBe('Ana');
  });

  it('falls back to the masked email and then to a dash', () => {
    expect(ownerLabel({ owner: 'an•••@ex•••.com' })).toBe('an•••@ex•••.com');
    expect(ownerLabel({})).toBe('—');
  });
});
