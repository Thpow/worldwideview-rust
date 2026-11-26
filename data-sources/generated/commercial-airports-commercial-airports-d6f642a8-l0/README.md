# Commercial Airports

WorldWideView Rust data-source package for `arcgis.d6f642a8f21e.l0`.

ArcGIS FeatureServer layer 'Commercial Airports' from 'Commercial_Airports'. The dataset provides users with information about airport locations and attributes and can be used for national and regional analysis applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d6f642a8f21e462a81d75e2e7216680f
- Service: https://services2.arcgis.com/NVedHJv6YhVCFBci/arcgis/rest/services/Commercial_Airports/FeatureServer
- Layer: `Commercial Airports` (`esriGeometryPoint`)
- Owner: `grock_CPCS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
