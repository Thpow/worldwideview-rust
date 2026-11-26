# BGS 625k Geology — Faults

WorldWideView Rust data-source package for `arcgis.5e54c7ead72e.l0`.

ArcGIS FeatureServer layer 'Faults' from 'BGS 625k Geology'. BGS 625k Geology for publication in the Living Atlas. Dataset includes Bedrock Geology, Superficial Geology and Linear features (faults).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5e54c7ead72e4f1e80e3a89ef85effc1
- Service: https://services3.arcgis.com/7bJVHfju2RXdGZa4/arcgis/rest/services/BGS_625k_geology/FeatureServer
- Layer: `Faults` (`esriGeometryPolyline`)
- Owner: `BritishGeologicalSurvey`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
