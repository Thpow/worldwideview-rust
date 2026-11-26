# CO WQT Cache la Poudre — Cities

WorldWideView Rust data-source package for `arcgis.d87cfdf33b8d.l0`.

ArcGIS FeatureServer layer 'Cities' from 'CO WQT_ Cache la Poudre_WFL1'. Colorado Water Trading Map: Cache la Poudre. Intended for Internal TFT use. Links to data can be given upon request. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d87cfdf33b8d4dff98d3b0d14918973a
- Service: https://services1.arcgis.com/AZDJPberyQGWzLFN/arcgis/rest/services/CO_WQT__Cache_la_Poudre_WFL1/FeatureServer
- Layer: `Cities` (`esriGeometryPoint`)
- Owner: `dion_freshwatertrust`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
