import { useEffect, useState } from 'react'
import {
  ArrowDown,
  ArrowLeft,
  ArrowRight,
  ArrowUp,
  Backpack,
  Compass,
  Globe,
  MapPin,
  RefreshCw,
  ShieldCheck,
  Users,
} from 'lucide-react'
import { cn } from '@/lib/utils'
import { parseGTColors } from '@/lib/gt-colors'
import type { LiveBot } from '@/lib/store'
import { Minimap } from '@/components/minimap'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Hint } from '@/components/ui/tooltip'
import { Card, KeyValue, StatCard, compact } from '@/components/common'
import { runCmd } from '../bot-actions'

export function OverviewTab({ bot }: { bot: LiveBot }) {
  const info = bot.track_info
  const inWorld = bot.status === 'in_game' && !!bot.world_name

  // Read the bot's own wrench dialog once when the tab opens (and the bot is in a world) if there is nothing recent.
  const profileAge = bot.profile ? Date.now() / 1000 - bot.profile.updated_at : Infinity
  useEffect(() => {
    if (inWorld && profileAge > 300) {
      void runCmd(bot.id, { type: 'refresh_profile' })
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [bot.id, inWorld])

  return (
    <div className="mx-auto flex max-w-6xl flex-col gap-4 p-4 sm:p-6">
      <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
        <StatCard label="World" value={inWorld ? bot.world_name : '–'} icon={Globe} tone="info" />
        <StatCard
          label="Position"
          value={inWorld ? `${Math.round(bot.pos_x)}, ${Math.round(bot.pos_y)}` : '–'}
          icon={MapPin}
          sub={inWorld ? 'tile x, y' : undefined}
        />
        <StatCard label="Players here" value={inWorld ? bot.players.size : '–'} icon={Users} />
        <StatCard
          label="Backpack"
          value={bot.inventory_slots > 0 ? `${bot.inventory.length}/${bot.inventory_slots}` : '–'}
          icon={Backpack}
          sub={bot.gems > 0 ? `${compact(bot.gems)} gems` : undefined}
        />
      </div>

      <div className="grid items-start gap-4 xl:grid-cols-[minmax(0,1fr)_340px]">
        <Card title="Minimap" hint="click to walk · scroll to zoom">
          <Minimap bot={bot} />
        </Card>

        <div className="flex flex-col gap-4">
          <Card title="Movement">
            <div className="flex flex-col gap-4">
              <WarpInput botId={bot.id} />
              <DPad botId={bot.id} />
            </div>
          </Card>

          <ProfileCard bot={bot} inWorld={inWorld} />

          <Card title="Account">
            <dl className="divide-y divide-border">
              <KeyValue label="Level">{info && info.level > 0 ? info.level : '–'}</KeyValue>
              <KeyValue label="Grow ID">{info && info.grow_id > 0 ? info.grow_id : '–'}</KeyValue>
              <KeyValue label="Awesomeness">{info ? info.awesomeness : '–'}</KeyValue>
              <KeyValue label="Playtime">
                {info && info.global_playtime > 0
                  ? `${Math.floor(info.global_playtime / 3600).toLocaleString()} h`
                  : '–'}
              </KeyValue>
              <KeyValue label="Install date">
                {info && info.install_date > 0
                  ? new Date(info.install_date * 1000).toLocaleDateString()
                  : '–'}
              </KeyValue>
            </dl>
            <Hint label="Accept the pending world access / invitation prompt">
              <Button
                variant="outline"
                size="sm"
                className="mt-3 w-full"
                onClick={() =>
                  runCmd(bot.id, { type: 'accept_access' }, { success: 'Access accepted', error: 'Could not accept access' })
                }
              >
                <ShieldCheck />
                Accept access
              </Button>
            </Hint>
          </Card>
        </div>
      </div>
    </div>
  )
}

/** What the game shows when the bot wrenches itself: level, active effects and account texts. */
function ProfileCard({ bot, inWorld }: { bot: LiveBot; inWorld: boolean }) {
  const [busy, setBusy] = useState(false)
  const p = bot.profile

  async function refresh() {
    setBusy(true)
    await runCmd(bot.id, { type: 'refresh_profile' }, { error: 'Could not read the profile' })
    setTimeout(() => setBusy(false), 1500)
  }

  const pct = p && p.xp_next > 0 ? Math.min(100, Math.round((p.xp / p.xp_next) * 100)) : 0
  const bad = (name: string) => /gems? cut|malady|cursed|frozen|duct tape/i.test(name)

  return (
    <Card
      title="Player status"
      hint="from wrenching itself"
      actions={
        <Hint label="Wrench the bot itself and read the result again">
          <Button variant="outline" size="sm" onClick={refresh} disabled={!inWorld || busy}>
            <RefreshCw className={cn(busy && 'animate-spin')} />
            Refresh
          </Button>
        </Hint>
      }
    >
      {!p ? (
        <p className="text-sm text-muted-foreground">
          {inWorld ? 'Reading… press Refresh if nothing shows up.' : 'Enter a world, then press Refresh.'}
        </p>
      ) : (
        <div className="flex flex-col gap-3">
          <div>
            <div className="flex items-baseline justify-between gap-2 text-sm">
              <span className="truncate font-medium">{p.name || bot.username}</span>
              <span className="tabular text-muted-foreground">Level {p.level}</span>
            </div>
            {p.xp_next > 0 && (
              <div className="mt-1.5" title={`${p.xp.toLocaleString()} / ${p.xp_next.toLocaleString()} XP`}>
                <div className="h-1.5 overflow-hidden rounded-full bg-secondary">
                  <div className="h-full rounded-full bg-primary" style={{ width: `${pct}%` }} />
                </div>
                <p className="tabular mt-1 text-xs text-muted-foreground">
                  {p.xp.toLocaleString()} / {p.xp_next.toLocaleString()} XP
                </p>
              </div>
            )}
          </div>

          <div>
            <p className="mb-1.5 text-xs font-medium text-muted-foreground">Active effects</p>
            {p.effects.length === 0 ? (
              <p className="text-sm text-muted-foreground">None</p>
            ) : (
              <ul className="flex flex-wrap gap-1.5">
                {p.effects.map((e, i) => (
                  <li
                    key={`${e.item_id}-${i}`}
                    className={cn(
                      'rounded-full border px-2.5 py-0.5 text-xs',
                      bad(e.name)
                        ? 'border-destructive/40 bg-destructive/10 text-destructive'
                        : 'border-border bg-secondary text-secondary-foreground',
                    )}
                  >
                    {e.name}
                  </li>
                ))}
              </ul>
            )}
          </div>

          {p.lines.length > 0 && (
            <ul className="flex flex-col gap-1 border-t border-border pt-3 text-xs text-muted-foreground">
              {p.lines.map((l, i) => (
                <li key={i} dangerouslySetInnerHTML={{ __html: parseGTColors(l) }} />
              ))}
            </ul>
          )}
          <p className="text-[11px] text-muted-foreground/80">
            Updated {new Date(p.updated_at * 1000).toLocaleTimeString()}
          </p>
        </div>
      )}
    </Card>
  )
}

function WarpInput({ botId }: { botId: number }) {
  const [worldName, setWorldName] = useState('')
  const [doorId, setDoorId] = useState('')
  const [busy, setBusy] = useState(false)

  async function doWarp(e?: React.FormEvent) {
    e?.preventDefault()
    const name = worldName.trim().toUpperCase()
    if (!name) return
    setBusy(true)
    const ok = await runCmd(
      botId,
      { type: 'warp', name, id: doorId.trim() },
      { success: `Warping to ${name}…`, error: 'Could not warp' },
    )
    setBusy(false)
    if (ok) setWorldName('')
  }

  return (
    <form onSubmit={doWarp} className="flex flex-col gap-1.5">
      <label htmlFor="warp-world" className="flex items-center gap-1.5 text-xs font-medium text-muted-foreground">
        <Compass className="size-3.5" />
        Warp to world
      </label>
      <div className="flex gap-2">
        <Input
          id="warp-world"
          className="uppercase"
          placeholder="World name"
          value={worldName}
          onChange={(e) => setWorldName(e.target.value)}
          autoComplete="off"
        />
        <Input
          className="w-20"
          placeholder="Door"
          aria-label="Door ID (optional)"
          value={doorId}
          onChange={(e) => setDoorId(e.target.value)}
          autoComplete="off"
        />
        <Button type="submit" disabled={!worldName.trim() || busy}>
          Warp
        </Button>
      </div>
    </form>
  )
}

function DPad({ botId }: { botId: number }) {
  const move = (x: number, y: number) => runCmd(botId, { type: 'move', x, y }, { error: 'Could not move' })

  const key = 'flex size-11 items-center justify-center rounded-lg border border-border bg-secondary text-secondary-foreground transition-colors hover:bg-accent active:translate-y-px'
  return (
    <div className="flex flex-col items-center gap-1.5">
      <p className="self-start text-xs font-medium text-muted-foreground">Move one tile</p>
      <div className="grid grid-cols-3 gap-1.5">
        <div />
        <button type="button" aria-label="Move up" className={key} onClick={() => move(0, -1)}>
          <ArrowUp className="size-4" />
        </button>
        <div />
        <button type="button" aria-label="Move left" className={key} onClick={() => move(-1, 0)}>
          <ArrowLeft className="size-4" />
        </button>
        <button type="button" aria-label="Move down" className={key} onClick={() => move(0, 1)}>
          <ArrowDown className="size-4" />
        </button>
        <button type="button" aria-label="Move right" className={key} onClick={() => move(1, 0)}>
          <ArrowRight className="size-4" />
        </button>
      </div>
    </div>
  )
}
