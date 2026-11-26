# 2015 Washington Drought Conditions — WA Drought By County

WorldWideView Rust data-source package for `arcgis.27ea03ca60eb.l0`.

ArcGIS FeatureServer layer 'WA_DroughtByCounty_' from '2015 Washington Drought Conditions'. Severest drought conditions recorded by the US Drought Monitor for the state of Washington by month, per county.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=27ea03ca60eb451384ea884d86da864f
- Service: https://services6.arcgis.com/tuxY7TQIaDhLWARO/arcgis/rest/services/2015_Washington_Drought_Conditions/FeatureServer
- Layer: `WA_DroughtByCounty_` (`esriGeometryPolygon`)
- Owner: `IDM800823153_ohiostate`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
