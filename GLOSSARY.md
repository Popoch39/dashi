# Dashi

A native desktop client that shows the analytics of the websites tracked by a self-hosted Umami server. It only reads: nothing in Umami is created, changed or deleted from here.

## Language

### Where the data comes from

**Server**:
A self-hosted installation of Umami, reached at its own URL.
_Avoid_: Instance, host, backend

**Connection**:
The link between the app and one Server, on behalf of one Umami user.
_Avoid_: Account, session, login

**Website**:
A site or app tracked by Umami, exactly as Umami defines it. It is the unit whose analytics are shown.
_Avoid_: Project, site, property

### Analytics

**Period**:
The span of time the analytics of a Website are shown for, ending now.
_Avoid_: Range, interval, window

**Previous period**:
The span of the same length just before the Period, which every Key figure is compared to.
_Avoid_: Comparison, baseline

**Key figure**:
One of the five numbers that sum up a Website over a Period: Visitors, Visits, Views, Bounce rate, Visit duration.
_Avoid_: Metric (Umami uses it for its breakdowns by page, country, etc.), stat, KPI

**Visitor**:
A distinct person seen on a Website during the Period, as Umami recognises them.
_Avoid_: User, session

**Visit**:
A continuous stretch of activity by one Visitor, who can make several.
_Avoid_: Session

**View**:
One page shown to a Visitor.
_Avoid_: Pageview, hit

**Traffic**:
The Visitors and Views of a Website over a Period, point by point, as the chart shows them.
_Avoid_: Audience, activity, pageviews

**Bounce rate**:
The share of Visits with a single View and no custom event.

**Visit duration**:
The average time between the first and the last activity of a Visit.
_Avoid_: Time on site, total time
