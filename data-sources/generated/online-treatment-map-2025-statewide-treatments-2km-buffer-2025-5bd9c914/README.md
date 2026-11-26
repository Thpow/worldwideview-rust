# Online Treatment Map 2025 — Statewide Treatments 2Km Buffer 2025

WorldWideView Rust data-source package for `arcgis.5bd9c9143fc7.l0`.

ArcGIS FeatureServer layer 'Statewide_Treatments_2Km_Buffer_2025' from 'Online_Treatment_Map_2025'. Current 2025 treatment areas used to create the online map for the NCDA Spongy Moth page. Create new layers and replace this layer each year used in Aerial Hazard Survey 2025 map. This can be removed once new layers are added during the treatment planning season.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5bd9c9143fc74a63b2ec05a4df19f20d
- Service: https://services6.arcgis.com/3Sj1fiIDvQtFfbvg/arcgis/rest/services/Online_Treatment_Map_2025/FeatureServer
- Layer: `Statewide_Treatments_2Km_Buffer_2025` (`esriGeometryPolygon`)
- Owner: `horvel_ncagr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
