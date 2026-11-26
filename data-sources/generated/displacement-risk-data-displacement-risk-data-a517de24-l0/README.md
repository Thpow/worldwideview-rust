# Displacement Risk Data

WorldWideView Rust data-source package for `arcgis.a517de249427.l0`.

ArcGIS FeatureServer layer 'Displacement_Risk_Data' from 'Displacement_Risk_Data'. Data collected from American Community Survey (ACS), U.S. Census Bureau; Consolidated Housing Affordability Strategy (CHAS), U.S. Department of Housing & Urban Development (HUD); Google; County elections data; Puget Sound Regional Council. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a517de2494274f9cb2b047a9c2e7873f
- Service: https://services6.arcgis.com/GWxg6t7KXELn1thE/arcgis/rest/services/Displacement_Risk_Data/FeatureServer
- Layer: `Displacement_Risk_Data` (`esriGeometryPolygon`)
- Owner: `gisadmin_PSRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
