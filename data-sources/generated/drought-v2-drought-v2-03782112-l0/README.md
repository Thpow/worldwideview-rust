# Drought (GazenskiK NWF)

WorldWideView Rust data-source package for `arcgis.03782112833f.l0`.

ArcGIS FeatureServer layer 'Drought_V2' from 'Drought_V2'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=03782112833f4effb83b520dbab0b880
- Service: https://services5.arcgis.com/qkLOhEDjXIs9Ufl0/arcgis/rest/services/Drought_V2/FeatureServer
- Layer: `Drought_V2` (`esriGeometryMultipoint`)
- Owner: `GazenskiK_NWF`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
