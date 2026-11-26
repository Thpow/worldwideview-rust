# Saskatchewan Oil and Gas IHS — Wells SH SK

WorldWideView Rust data-source package for `arcgis.eab67e997a11.l1`.

ArcGIS FeatureServer layer 'Wells_SH_SK' from 'Saskatchewan Oil and Gas IHS'. IHS data, download June 2022 showing Oil and Gas well sites and pipelines

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eab67e997a1142609dde1d63554b31d4
- Service: https://services3.arcgis.com/x1TkFfsiumPGDEXQ/arcgis/rest/services/Saskatchewan_Oil_and_Gas_IHS/FeatureServer
- Layer: `Wells_SH_SK` (`esriGeometryPoint`)
- Owner: `RFNowGISAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
