# Water Utilities — Fire Hydrant

WorldWideView Rust data-source package for `arcgis.bc487681f5fb.l0`.

ArcGIS FeatureServer layer 'Fire Hydrant' from 'Water Utilities'. Authoritative water system utility dataset for the City of North Chicago, including mains, hydrants, valves, and main breaks.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bc487681f5fb43ff9ecd41fce4782117
- Service: https://services5.arcgis.com/dUVPCTd3mmy0bK3k/arcgis/rest/services/Water_Utilities/FeatureServer
- Layer: `Fire Hydrant` (`esriGeometryPoint`)
- Owner: `officegisuser`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
