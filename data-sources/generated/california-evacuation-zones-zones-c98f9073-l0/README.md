# California Evacuation Zones

WorldWideView Rust data-source package for `arcgis.c98f9073bd66.l0`.

ArcGIS FeatureServer layer 'zones' from 'California Evacuation Zones'. Active evacuation zones in California.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c98f9073bd6647a384c319024c7e222e
- Service: https://services.arcgis.com/pGfbNJoYypmNq86F/arcgis/rest/services/ca_evac_zones/FeatureServer
- Layer: `zones` (`esriGeometryPolygon`)
- Owner: `ARC_J.R..Matchett_594398`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
