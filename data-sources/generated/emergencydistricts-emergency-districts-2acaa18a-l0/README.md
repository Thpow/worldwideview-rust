# Emergency Districts

WorldWideView Rust data-source package for `arcgis.2acaa18ab7e6.l0`.

ArcGIS FeatureServer layer 'Emergency Districts' from 'EmergencyDistricts'. Used to define areas in the Gulf Shores City Limits for emergency purposes including hurricane evacuation and re-entry. Also shows Baldwin Co. Hurricane Zones 1 & 2 within the Police Jurisdiction and in the Fort Morgan Area. Rev July2026 by Ord 2224

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2acaa18ab7e643c4977c9fe1222bbdbd
- Service: https://services2.arcgis.com/d53H8HWVL7iicQLS/arcgis/rest/services/EmergencyDistricts/FeatureServer
- Layer: `Emergency Districts` (`esriGeometryPolygon`)
- Owner: `sdhenderson`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
