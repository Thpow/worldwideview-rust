# Mean Seasonal Precipitation — NJ County Boundaries

WorldWideView Rust data-source package for `arcgis.0287558b6ff2.l0`.

ArcGIS FeatureServer layer 'NJ County Boundaries' from 'Mean Seasonal Precipitation_WFL1'. Mean monthly precipitation is one indicator of how wet or dry a place may be at different times of the year. Comparing values for mean monthly precipitation over time can indicate a trend toward wetter or drier conditions. Precipitation was modeled under the International Panel on Climate Change (IPCC) representative concentration pathways (RCP) 4.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0287558b6ff24f21af040e240eda1daf
- Service: https://services1.arcgis.com/ze0XBzU1FXj94DJq/arcgis/rest/services/Mean_Seasonal_Precipitation_WFL1/FeatureServer
- Layer: `NJ County Boundaries` (`esriGeometryPolygon`)
- Owner: `ljmarxen_rutgers`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
