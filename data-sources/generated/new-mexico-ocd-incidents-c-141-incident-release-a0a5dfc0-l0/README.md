# New Mexico OCD Incidents (C-141) — Incident Release

WorldWideView Rust data-source package for `arcgis.a0a5dfc0206c.l0`.

ArcGIS FeatureServer layer 'Incident Release' from 'New Mexico OCD Incidents (C-141)'. The C-141 Release Notification and Corrective Action form is used by Operators to notify, request approvals, and communicate the progress of unauthorized Oil & Gas releases pursuant to 19.15.29 NMAC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a0a5dfc0206c4cd8a40023badae1114c
- Service: https://gis.emnrd.nm.gov/arcgis/rest/services/OCDView/Incidents_Public/FeatureServer
- Layer: `Incident Release` (`esriGeometryPoint`)
- Owner: `jlivengood_EMNRD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
