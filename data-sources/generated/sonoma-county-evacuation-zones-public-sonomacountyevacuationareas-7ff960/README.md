# Sonoma County Evacuation Zones public — Sonoma County Evacuation Areas

WorldWideView Rust data-source package for `arcgis.7ff960f1654e.l0`.

ArcGIS FeatureServer layer 'SonomaCountyEvacuationAreas' from 'Sonoma County Evacuation Zones public'. This feature service is the Sonoma County Evacuation Zones for all unincorporated areas and cities with the exception of zones for the City of Santa Rosa. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7ff960f1654e48fc9fb1b3f01d580646
- Service: https://services1.arcgis.com/P5Mv5GY5S66M8Z1Q/arcgis/rest/services/Sonoma_County_Evacuation_Areas_public/FeatureServer
- Layer: `SonomaCountyEvacuationAreas` (`esriGeometryPolygon`)
- Owner: `eocgisfc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
