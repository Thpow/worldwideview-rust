# TPWD Artificial Reefs Hosted Data ( ) — Artificial Reef Points

WorldWideView Rust data-source package for `arcgis.648cf8145625.l0`.

ArcGIS FeatureServer layer 'Artificial__Reef__Points' from 'TPWD Artificial Reefs Hosted Data v2 (Deprecated)'. TPWD Coastal Fisheries authoritative data supporting the Artificial Reefs Interactive Mapping Application. Published data layers from ArcMap 10.6 on December 2020. Updates of data HAVE occurred in AGO since the original upload.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=648cf81456254a9bbe02a2614b27f7c1
- Service: https://services1.arcgis.com/1mtXwieMId59thmg/arcgis/rest/services/ARData_Final/FeatureServer
- Layer: `Artificial__Reef__Points` (`esriGeometryPoint`)
- Owner: `TPWD_CoastalFisheries`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
