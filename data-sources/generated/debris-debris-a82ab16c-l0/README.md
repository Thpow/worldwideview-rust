# Debris: Debris

WorldWideView Rust data-source package for `arcgis.a82ab16ce066.l0`.

ArcGIS FeatureServer layer 'Debris' from 'Debris'. Point feature layer displaying space debris from 4 main collisions: Cosmos 1408 antisatellite weapon test, Cosmos 2251 and Iridium 33 and Fengyun 1C anti-satellite test.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a82ab16ce066481f94a08c6ccdb5ecb4
- Service: https://services9.arcgis.com/FF3qnCUixr5w9JQi/arcgis/rest/services/Debris/FeatureServer
- Layer: `Debris` (`esriGeometryPoint`)
- Owner: `RNicola@esri.com_geoxc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
