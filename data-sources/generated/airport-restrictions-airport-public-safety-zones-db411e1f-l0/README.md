# Airport Restrictions — Airport Public Safety Zones

WorldWideView Rust data-source package for `arcgis.db411e1f9b5f.l0`.

ArcGIS FeatureServer layer 'Airport Public Safety Zones' from 'Airport Restrictions'. Includes data published by: Department of Housing, Local Government, and Heritage As part of a review of the Solar Planning Exemptions set out in the Planning and Development Regulations 2001, the Department in conjunction with relevant statutory stakeholders (namely the Irish aviation Authority (IAA), Department of Defence and the HSE) considered 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=db411e1f9b5f4efe9680e2abd997fbb2
- Service: https://services-eu1.arcgis.com/eivETUtIaP8x2Pdh/arcgis/rest/services/Airport_Restrictions/FeatureServer
- Layer: `Airport Public Safety Zones` (`esriGeometryPolygon`)
- Owner: `waterfordcouncil.ie`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
