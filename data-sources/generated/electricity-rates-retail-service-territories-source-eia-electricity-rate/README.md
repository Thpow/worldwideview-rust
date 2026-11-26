# Electricity Rates & Retail Service Territories (Source: EIA): Electricity Rates (Median) Resolution 5

WorldWideView Rust data-source package for `arcgis.1ec5831c62d0.l2`.

ArcGIS FeatureServer layer 'Electricity Rates (Median) Resolution 5' from 'Electricity Rates & Retail Service Territories (Source: EIA)'. Spatially detailed data on electricity rates, sales, and revenues across U.S. and Canadian electric retail service territories from 2000 to 2024, including median, mean, and maximum rates represented in hexagonal grids for analysis by customer type.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1ec5831c62d04eb081b64a3f864d6f84
- Service: https://services8.arcgis.com/peDZJliSvYims39Q/arcgis/rest/services/Electricity_Rates_H3_Res5/FeatureServer
- Layer: `Electricity Rates (Median) Resolution 5` (`esriGeometryPolygon`)
- Owner: `layermanager`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
