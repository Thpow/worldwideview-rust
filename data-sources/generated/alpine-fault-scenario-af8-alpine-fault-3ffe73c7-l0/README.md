# Alpine Fault Scenario — AF8 Alpine Fault

WorldWideView Rust data-source package for `arcgis.3ffe73c7ea1d.l0`.

ArcGIS FeatureServer layer 'AF8 Alpine Fault' from 'Alpine Fault Scenario'. Data relating to the Alpine Fault AF8 South to North scenario. This data was obtained from the AF8 working group for Te Waipounamu, and shared to the public through Otago's Civil Defence AGOL platform.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3ffe73c7ea1d4db7b1da39598587e6cb
- Service: https://services-ap1.arcgis.com/F26II9HjEhOOA8UC/arcgis/rest/services/Alpine_Fault_Scenario/FeatureServer
- Layer: `AF8 Alpine Fault` (`esriGeometryPolyline`)
- Owner: `EM_Otago`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
