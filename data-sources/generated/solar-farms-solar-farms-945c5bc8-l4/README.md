# Solar Farms (hrpdcgis)

WorldWideView Rust data-source package for `arcgis.945c5bc82dbc.l4`.

ArcGIS FeatureServer layer 'Solar Farms ' from 'Solar Farms '. The location of solar farms and other solar projects in Hampton Roads. Current through June 2024.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=945c5bc82dbc41309dbd106236f5c86e
- Service: https://services3.arcgis.com/IFfZzsUkSirJaEqg/arcgis/rest/services/Solar_Farms_/FeatureServer
- Layer: `Solar Farms ` (`esriGeometryPoint`)
- Owner: `hrpdcgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
