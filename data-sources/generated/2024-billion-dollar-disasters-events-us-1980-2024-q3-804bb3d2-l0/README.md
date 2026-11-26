# 2024 Billion Dollar Disasters

WorldWideView Rust data-source package for `arcgis.804bb3d255bb.l0`.

ArcGIS FeatureServer layer 'events-US-1980-2024-Q3' from '2024 Billion Dollar Disasters'. This hosted feature layer contains data for the severe weather events which can be found in Baron Weather's 2024 U.S. Extreme Weather in Review experience.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=804bb3d255bb44bdb46a98e824c76416
- Service: https://services6.arcgis.com/LT1iWT50Endhh6TU/arcgis/rest/services/2024_Billion_Dollar_Disasters/FeatureServer
- Layer: `events-US-1980-2024-Q3` (`esriGeometryPoint`)
- Owner: `jeffhuffman`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
