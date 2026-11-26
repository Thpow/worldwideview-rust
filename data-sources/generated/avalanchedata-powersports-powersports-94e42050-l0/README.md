# Avalanche Data Powersports

WorldWideView Rust data-source package for `arcgis.94e42050dfe2.l0`.

ArcGIS FeatureServer layer 'Powersports' from 'AvalancheData_Powersports'. Southeast Idaho Powersports Dealers and Moto Brands

- ArcGIS item: https://www.arcgis.com/home/item.html?id=94e42050dfe241d3a316bc2971ed8f56
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/AvalancheData_Powersports/FeatureServer
- Layer: `Powersports` (`esriGeometryPoint`)
- Owner: `28172015100706218614401_usfs`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
