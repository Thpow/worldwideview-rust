# Low Poverty Index

WorldWideView Rust data-source package for `arcgis.3419cb4c7aa1.l20`.

ArcGIS FeatureServer layer 'Low_Poverty_Index' from 'Low Poverty Index'. The Low Poverty Index captures the depth and intensity of poverty in a given neighborhood. The index is based on the poverty rate which is determined at the census tract level.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3419cb4c7aa144b2bc54671f58b580f4
- Service: https://services.arcgis.com/VTyQ9soqVukalItT/arcgis/rest/services/Low_Poverty_Index/FeatureServer
- Layer: `Low_Poverty_Index` (`esriGeometryPolygon`)
- Owner: `HUD.Official.Content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
