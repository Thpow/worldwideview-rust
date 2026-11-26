# Addressing_Energov_WFL1: Addresses

WorldWideView Rust data-source package for `arcgis.bc11c3532f40.l1`.

ArcGIS FeatureServer layer 'Addresses' from 'Addressing_Energov_WFL1'. This web map data-set is a point and polygon representation of City of Pembroke Pines addressing and parcels. The app is to be used by field and office staff to review and verify location and other information about the city's addressing and parcels.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bc11c3532f4044b9a50cc1ba9dac06b2
- Service: https://services6.arcgis.com/OlJkQnf39yF1a7pM/arcgis/rest/services/Addressing_Energov_WFL1/FeatureServer
- Layer: `Addresses` (`esriGeometryPoint`)
- Owner: `aallen_PPines`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
