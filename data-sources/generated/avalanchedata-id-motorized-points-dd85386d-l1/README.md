# Avalanche Data ID Motorized — Points

WorldWideView Rust data-source package for `arcgis.dd85386df4a3.l1`.

ArcGIS FeatureServer layer 'Points' from 'AvalancheData_ID_Motorized'. Idaho motorized avalanche accidents since 1950. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dd85386df4a342f0a9134345fada40c3
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/AvalancheData_ID_Motorized/FeatureServer
- Layer: `Points` (`esriGeometryPoint`)
- Owner: `28172015100706218614401_usfs`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
