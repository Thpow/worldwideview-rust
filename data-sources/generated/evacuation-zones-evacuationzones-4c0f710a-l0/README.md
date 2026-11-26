# Evacuation Zones (Lee County FLGIS)

WorldWideView Rust data-source package for `arcgis.4c0f710a6bf9.l0`.

ArcGIS FeatureServer layer 'EvacuationZones' from 'Evacuation Zones'. Evacuation zones designated by Lee County Emergency Management for Lee County, Florida

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4c0f710a6bf94048b02a2f76a8bc3cb7
- Service: https://services2.arcgis.com/LvWGAAhHwbCJ2GMP/arcgis/rest/services/EvacuationZones/FeatureServer
- Layer: `EvacuationZones` (`esriGeometryPolygon`)
- Owner: `LeeCountyFLGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
