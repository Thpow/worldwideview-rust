# SBVA Hazard Map — FEMA Special Flood Hazard Areas

WorldWideView Rust data-source package for `arcgis.6176206b2074.l0`.

ArcGIS FeatureServer layer 'FEMA Special Flood Hazard Areas' from 'SBVA Hazard Map'. Hazard layers detailing existing FEMA flood zones and projected sea level rise impacts for Santa Barbara through 2100 to support coastal planning and resilience.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6176206b20744fb79a49540c00b4934e
- Service: https://services3.arcgis.com/hMpg7vsYb74pEKjX/arcgis/rest/services/SBVA_Hazard_Map/FeatureServer
- Layer: `FEMA Special Flood Hazard Areas` (`esriGeometryPolygon`)
- Owner: `tbolton@SantaBarbaraCA.gov_santabarbara`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
