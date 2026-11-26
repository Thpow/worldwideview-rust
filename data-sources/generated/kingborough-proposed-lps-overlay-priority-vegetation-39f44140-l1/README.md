# Kingborough Proposed LPS Overlay — Priority Vegetation

WorldWideView Rust data-source package for `arcgis.39f44140d445.l1`.

ArcGIS FeatureServer layer 'Priority Vegetation' from 'Kingborough_Proposed_LPS_Overlay'. This contains a lot of special areas such as hazard areas, precinct plan areas and significant tree areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=39f44140d4454d6b9ec3aa8888481b39
- Service: https://services5.arcgis.com/lWw4rJ1kc3VHNAmD/arcgis/rest/services/Kingborough_Proposed_LPS_Overlay/FeatureServer
- Layer: `Priority Vegetation` (`esriGeometryPolygon`)
- Owner: `Kingborough`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
