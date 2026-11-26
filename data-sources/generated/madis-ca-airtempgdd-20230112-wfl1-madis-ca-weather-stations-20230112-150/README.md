# MADIS CA AirTempGDD 20230112 — MADIS CA Weather Stations 20230112

WorldWideView Rust data-source package for `arcgis.1505b690c2b0.l0`.

ArcGIS FeatureServer layer 'MADIS CA Weather Stations 20230112' from 'MADIS_CA_AirTempGDD_20230112_WFL1'. MADIS station air temperature readings for California on January 12, 2023 converted to Growing Degree-Days (GDD) for various crops.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1505b690c2b04259a9d4921045643975
- Service: https://services.arcgis.com/hRUr1F8lE8Jq2uJo/arcgis/rest/services/MADIS_CA_AirTempGDD_20230112_WFL1/FeatureServer
- Layer: `MADIS CA Weather Stations 20230112` (`esriGeometryPoint`)
- Owner: `jame5540@esri.com_esrifederal`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
