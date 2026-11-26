# EvacuationShelter: EvacuationShelter

WorldWideView Rust data-source package for `arcgis.faf5e6fc613e.l0`.

ArcGIS FeatureServer layer 'EvacuationShelter' from 'EvacuationShelter'. The Evacuation Shelter layer shows locations of Sarasota County hurricane evacuation shelters.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=faf5e6fc613e4aa7b0a901e9e206ed66
- Service: https://ags3.scgov.net/server/rest/services/Hosted/EvacuationShelter/FeatureServer
- Layer: `EvacuationShelter` (`esriGeometryPoint`)
- Owner: `dcoley_sarco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
