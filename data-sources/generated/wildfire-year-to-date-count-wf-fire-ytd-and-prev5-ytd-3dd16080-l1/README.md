# Wildfire Year-to-Date Count — wf fire ytd and prev5 ytd

WorldWideView Rust data-source package for `arcgis.3dd1608027bb.l1`.

ArcGIS FeatureServer layer 'wf_fire_ytd_and_prev5_ytd' from 'Wildfire Year-to-Date Count'. This service contains year-to-date wildfire data for the previous five years in the Forest Protection Area of Alberta.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3dd1608027bb4ae3996cfea8cc60a6df
- Service: https://services.arcgis.com/Eb8P5h4CJk8utIBz/arcgis/rest/services/wildfire_prev5_ytd/FeatureServer
- Layer: `wf_fire_ytd_and_prev5_ytd` (`esriGeometryPoint`)
- Owner: `WMBappServices`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
