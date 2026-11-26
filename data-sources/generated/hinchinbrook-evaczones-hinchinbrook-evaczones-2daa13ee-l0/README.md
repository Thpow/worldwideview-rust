# Hinchinbrook EvacZones

WorldWideView Rust data-source package for `arcgis.2daa13ee57c5.l0`.

ArcGIS FeatureServer layer 'Hinchinbrook_EvacZones' from 'Hinchinbrook_EvacZones'. Council storm tide evacuation zones.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2daa13ee57c54eaeaf74ad26b4a67c65
- Service: https://services1.arcgis.com/vkTwD8kHw2woKBqV/arcgis/rest/services/Hinchinbrook_EvacZones/FeatureServer
- Layer: `Hinchinbrook_EvacZones` (`esriGeometryPolygon`)
- Owner: `SDCCPlanning_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
