# County Online — Private Wells

WorldWideView Rust data-source package for `arcgis.dc5811df7df5.l24`.

ArcGIS FeatureServer layer 'Private Wells' from 'County Online'. Albemarle County GIS Data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dc5811df7df541bda37e60730e1239c5
- Service: https://services2.arcgis.com/OS21qeuPwRnS7y5V/arcgis/rest/services/County_Online/FeatureServer
- Layer: `Private Wells` (`esriGeometryPoint`)
- Owner: `jray_ACSA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
