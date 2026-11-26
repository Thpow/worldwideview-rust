# Meet America's Coral Reefs (Service) — Florida

WorldWideView Rust data-source package for `arcgis.a06f196d5b48.l0`.

ArcGIS FeatureServer layer 'Florida' from 'Meet America's Coral Reefs (Service)'. This service shows the location of the 8 primary locations of coral reefs within the jurisdiction of the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a06f196d5b4849448f1c2bf1a332fd0b
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/DRAFTMeetYourReefsNEW/FeatureServer
- Layer: `Florida` (`esriGeometryPoint`)
- Owner: `khollerb_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
