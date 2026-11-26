# USA Electricity Rates - Electric Retail Service Territories and Hexagons: Electricity Rates (Median) Resolution 5

WorldWideView Rust data-source package for `arcgis.3f717719a01b.l2`.

ArcGIS FeatureServer layer 'Electricity Rates (Median) Resolution 5' from 'USA Electricity Rates - Electric Retail Service Territories and Hexagons'. This layer contains electricity rates data in the United States from the U.S. Energy Information Administration (EIA) from 2000 to 2025. Data will be updated once a year as new values are added in October. Data is sourced from EIA Form 861, and joined to Electrical Retail Service Territories boundaries. H3 Resolution 5 hexagons grids were created t

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3f717719a01b45dc84e6a1dff6e031fc
- Service: https://services8.arcgis.com/peDZJliSvYims39Q/arcgis/rest/services/Electricity_Rates_H3_Res5/FeatureServer
- Layer: `Electricity Rates (Median) Resolution 5` (`esriGeometryPolygon`)
- Owner: `esri_policymaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
