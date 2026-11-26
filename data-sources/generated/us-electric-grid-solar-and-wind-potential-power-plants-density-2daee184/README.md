# US Electric Grid Solar and Wind Potential — Power Plants (Density)

WorldWideView Rust data-source package for `arcgis.2daee1840013.l7`.

ArcGIS FeatureServer layer 'Power Plants (Density)' from 'US Electric Grid Solar and Wind Potential'. A map of the US electric grid showing the location of power plants and transmission lines, solar irradiance in three timeframes (January, July, and annually) and wind speed at 100m height (annually).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2daee1840013497cb1291f4713d795a6
- Service: https://services2.arcgis.com/bB9Y1bGKerz1PTl5/arcgis/rest/services/US_Electric_Grid_Solar_and_Wind_Potential/FeatureServer
- Layer: `Power Plants (Density)` (`esriGeometryPoint`)
- Owner: `MatthewD_SLUSTL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
