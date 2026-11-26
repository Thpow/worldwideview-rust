# Cone of Uncertainty — Forecast Position

WorldWideView Rust data-source package for `arcgis.719d91fb0833.l0`.

ArcGIS FeatureServer layer 'Forecast Position' from 'Cone of Uncertainty'. Due to the complexity of ocean atmospheric interactions, there are many different factors that can influence the path of a hurricane. This uncertainty is represented on the map by a cone. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=719d91fb0833474a91007156898e1a53
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Active_Hurricanes_v1/FeatureServer
- Layer: `Forecast Position` (`esriGeometryPoint`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
