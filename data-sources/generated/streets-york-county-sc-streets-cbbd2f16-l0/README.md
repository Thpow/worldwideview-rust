# Streets (York County, SC) — Streets

WorldWideView Rust data-source package for `arcgis.cbbd2f167d4f.l0`.

ArcGIS FeatureServer layer 'Streets' from 'Streets (York County, SC)'. The streets or roadway centerline layer consists of linear features which represent the roads in York County, South Carolina. Streets are updated daily by York County and City of Rock Hill staff, who maintain these data as the authoritative source for the jurisdiction.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cbbd2f167d4f42b4994e440672e06d2c
- Service: https://services1.arcgis.com/2AGLxyiJoNiVHKwq/arcgis/rest/services/Streets/FeatureServer
- Layer: `Streets` (`esriGeometryPolyline`)
- Owner: `yorkcountysc_gisonline`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
