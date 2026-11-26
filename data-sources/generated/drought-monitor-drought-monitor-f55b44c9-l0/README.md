# Drought Monitor (MRA Leadership)

WorldWideView Rust data-source package for `arcgis.f55b44c9094f.l0`.

ArcGIS FeatureServer layer 'Drought_Monitor' from 'Drought_Monitor'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f55b44c9094f43f39af0bec111d15717
- Service: https://services5.arcgis.com/stT3RLWBvteJW1Ok/arcgis/rest/services/Drought_Monitor/FeatureServer
- Layer: `Drought_Monitor` (`esriGeometryPolygon`)
- Owner: `MRALeadership`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
