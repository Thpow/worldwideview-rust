# IDOT Waterway Ferries: Waterway Ferries

WorldWideView Rust data-source package for `arcgis.70dd381f42b0.l0`.

ArcGIS FeatureServer layer 'Waterway Ferries' from 'IDOT Waterway Ferries'. Ferry services are offered to Illinois residents and visitors in order to improve access across bordering Illinois. IDOT owns and operates two free ferries that travel across the Illinois River.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=70dd381f42b04af2ac5684e202a9d893
- Service: https://services2.arcgis.com/aIrBD8yn1TDTEXoz/arcgis/rest/services/Waterway_Ferries/FeatureServer
- Layer: `Waterway Ferries` (`esriGeometryPoint`)
- Owner: `IDOTAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
