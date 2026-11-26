# MoretonBay EvacZones

WorldWideView Rust data-source package for `arcgis.e5b891e6cf7f.l0`.

ArcGIS FeatureServer layer 'MoretonBay_EvacZones' from 'MoretonBay_EvacZones'. Council storm tide evacuation zones.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e5b891e6cf7f4851908320fc026cda71
- Service: https://services1.arcgis.com/vkTwD8kHw2woKBqV/arcgis/rest/services/MoretonBay_EvacZones/FeatureServer
- Layer: `MoretonBay_EvacZones` (`esriGeometryPolygon`)
- Owner: `SDCCPlanning_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
