# Fgbnms ROV Tracks

WorldWideView Rust data-source package for `arcgis.3d3857ac0b0d.l0`.

ArcGIS FeatureServer layer 'FGBNMS_ROV_Tracks' from 'FGBNMS_ROV_Tracks'. Tracks from remotely operated vehicle dives by Flower Garden Banks National Marine Sanctuary, 2001 - 2019

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3d3857ac0b0d4efc9329a1dd54c85336
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/FGBNMS_ROV_Tracks/FeatureServer
- Layer: `FGBNMS_ROV_Tracks` (`esriGeometryPolyline`)
- Owner: `Marissa.Nuttall_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
