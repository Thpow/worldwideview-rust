# Research Station

WorldWideView Rust data-source package for `arcgis.f77c422c65a0.l3`.

ArcGIS FeatureServer layer 'ResearchStation' from 'Research Station'. Research station for studying coral bleaching in the Great Barrier Reef.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f77c422c65a0488daf10d300bf478a63
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/Research_Station/FeatureServer
- Layer: `ResearchStation` (`esriGeometryPoint`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
