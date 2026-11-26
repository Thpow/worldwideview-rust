# Nearby Regional Hazards SD — Nearby Regional Hazards 2022

WorldWideView Rust data-source package for `arcgis.3066cee7a70e.l0`.

ArcGIS FeatureServer layer 'Nearby_Regional_Hazards_2022' from 'Nearby_Regional_Hazards_SD'. Includes the San Diego County areas that fall outside of the coverage areas for flooding and tsunami data in the Know Your Hazards app.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3066cee7a70e4c54badbf6f8284a6612
- Service: https://services1.arcgis.com/1vIhDJwtG5eNmiqX/arcgis/rest/services/Nearby_Regional_Hazards_SD/FeatureServer
- Layer: `Nearby_Regional_Hazards_2022` (`esriGeometryPolygon`)
- Owner: `oes_services`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
