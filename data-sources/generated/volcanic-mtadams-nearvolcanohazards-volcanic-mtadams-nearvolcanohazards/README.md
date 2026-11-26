# Volcanic MtAdams Near Volcano Hazards

WorldWideView Rust data-source package for `arcgis.498466814619.l16`.

ArcGIS FeatureServer layer 'Volcanic_MtAdams_NearVolcanoHazards' from 'Volcanic_MtAdams_NearVolcanoHazards'. The purpose of this compilation is to provide information on volcanic hazards in Washington State.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4984668146194afb90b68fd31083d801
- Service: https://services3.arcgis.com/uKh72TYBlxpm42Cm/arcgis/rest/services/Volcanic_MtAdams_NearVolcanoHazards/FeatureServer
- Layer: `Volcanic_MtAdams_NearVolcanoHazards` (`esriGeometryPolygon`)
- Owner: `SkamaniaGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
