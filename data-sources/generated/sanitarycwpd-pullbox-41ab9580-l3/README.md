# Sanitary CWPD — PullBox

WorldWideView Rust data-source package for `arcgis.41ab95801f2c.l3`.

ArcGIS FeatureServer layer 'PullBox' from 'SanitaryCWPD'. Sanitary

- ArcGIS item: https://www.arcgis.com/home/item.html?id=41ab95801f2c402ea1fbc09b07da255c
- Service: https://services.arcgis.com/M5UrDFRz2ZRTplQC/arcgis/rest/services/SanitaryCWPD/FeatureServer
- Layer: `PullBox` (`esriGeometryPoint`)
- Owner: `mryan@centervilleohio.gov_centervilleohio`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
