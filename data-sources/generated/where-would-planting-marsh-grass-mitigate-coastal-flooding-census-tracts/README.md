# Where Would Planting Marsh Grass Mitigate Coastal Flooding? — Census Tracts

WorldWideView Rust data-source package for `arcgis.1c05254e62a3.l0`.

ArcGIS FeatureServer layer 'Census Tracts' from 'Where Would Planting Marsh Grass Mitigate Coastal Flooding?'. U.S. 2010 census tracts that would benefit most from growing marsh grass. This layer is one in a collection of climate resilience planning intervention layers, which help local jurisdictions prioritize mitigation strategies to combat the effects of sea level rise. Inspired by the U.S. Census Bureau The Opportunity Project (TOP).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1c05254e62a346448fd58d63da4f1474
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/Climate_Resilience_Planning_Census_Tracts/FeatureServer
- Layer: `Census Tracts` (`esriGeometryPolygon`)
- Owner: `esri_environment`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
