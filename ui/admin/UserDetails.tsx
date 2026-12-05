/**
 * What USERS tells of a user (RULES.md D87): how it signs in, the
 * certificates it refuses by when they were issued, whether the owner
 * protects it from every holder of USER_ADMIN, whether the node pins it,
 * and whether its log of statements is on
 * ([DOC operator/05-users.md How a user signs in],
 * [DOC operator/05-users.md Protected users],
 * [DOC operator/05-users.md Pinned users]).
 */
import type { User } from "../ipc/catalog";

/** The rows said of `user`, each a name and its value in words. */
export function userSaid(user: User): readonly (readonly [string, string])[] {
  return [
    ["Signs in by", user.signIn ?? "not told"],
    [
      "Certificates refused",
      user.certificateCutoff === null ? "none" : `those issued before ${user.certificateCutoff}`,
    ],
    ["Protected from USER_ADMIN", user.protected ? "yes" : "no"],
    ["Pinned by the node", user.pinned ? "yes: its sign-in and protection are kept" : "no"],
    ["Statement log", user.statementLog ? "on" : "off"],
  ];
}

/** The details of `user`, as USERS shows it to the session. */
export function UserDetails({ user }: { readonly user: User }) {
  return (
    <dl className="details-list" aria-label={`About ${user.name}`}>
      {userSaid(user).map(([name, value]) => (
        <div key={name}>
          <dt>{name}</dt>
          <dd>{value}</dd>
        </div>
      ))}
    </dl>
  );
}
