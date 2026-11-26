# Olds College Ag — weather stations

WorldWideView Rust data-source package for `arcgis.80da85efe182.l0`.

ArcGIS FeatureServer layer 'weather stations' from 'Olds_College_Ag'. Olds College Agriculture

- ArcGIS item: https://www.arcgis.com/home/item.html?id=80da85efe1824aada89fa12762fa5d00
- Service: https://services5.arcgis.com/7tj7rgpq1fcYCLtB/arcgis/rest/services/Olds_College_Ag/FeatureServer
- Layer: `weather stations` (`esriGeometryPoint`)
- Owner: `bhoffos`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
