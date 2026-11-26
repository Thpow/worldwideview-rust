# EvacShelterHosted: EvacShelterHosted

WorldWideView Rust data-source package for `arcgis.360a5969ed78.l0`.

ArcGIS FeatureServer layer 'EvacShelterHosted' from 'EvacShelterHosted'. The Evacuation Shelter layer shows locations of Sarasota County hurricane evacuation shelters.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=360a5969ed78453db62aeec389e15c0b
- Service: https://services3.arcgis.com/icrWMv7eBkctFu1f/arcgis/rest/services/EvacShelterHosted/FeatureServer
- Layer: `EvacShelterHosted` (`esriGeometryPoint`)
- Owner: `dcoley_sarco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
