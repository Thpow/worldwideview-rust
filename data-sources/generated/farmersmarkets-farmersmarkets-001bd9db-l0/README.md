# Farmers Markets (Esri Training Svc)

WorldWideView Rust data-source package for `arcgis.001bd9db26f8.l0`.

ArcGIS FeatureServer layer 'FarmersMarkets' from 'FarmersMarkets'. Farmers market locations near Union County, NC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=001bd9db26f84c83ba805c0fec4c197d
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/FarmersMarkets/FeatureServer
- Layer: `FarmersMarkets` (`esriGeometryPoint`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
