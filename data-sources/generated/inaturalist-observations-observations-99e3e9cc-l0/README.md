# iNaturalist Observations: Observations

WorldWideView Rust data-source package for `arcgis.99e3e9ccfaec.l0`.

ArcGIS FeatureServer layer 'Observations' from 'iNaturalist Observations'. Historical collection of global species observations and photographs submitted by the iNaturalist user community. Observations are also summarized within H3 hexbins. (Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=99e3e9ccfaec422db6d4266569aa19d7
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/iNat_PreUC_View/FeatureServer
- Layer: `Observations` (`esriGeometryPoint`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
