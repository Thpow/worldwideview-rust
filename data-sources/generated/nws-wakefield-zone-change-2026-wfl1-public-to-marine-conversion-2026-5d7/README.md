# NWS Wakefield Zone Change 2026 — Public To Marine Conversion 2026

WorldWideView Rust data-source package for `arcgis.5d77d057b38e.l8`.

ArcGIS FeatureServer layer 'Public To Marine Conversion 2026' from 'NWS Wakefield Zone Change 2026_WFL1'. Marine Zone ANZ638, served by NWS WFO Wakefield, VA, will be expanded slightly to include adjacent portions of Chuckatuck Creek, as well as the Elizabeth and Nansemond Rivers. These areas in the marine zone expansion will mostly be carved from the land-based zones of the adjacent VA cities of Norfolk, Suffolk, and Chesapeake, as well as Isle of Wig

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5d77d057b38e499a989450ab9e53f4ac
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/NWS_Wakefield_Zone_Change_2026_WFL1/FeatureServer
- Layer: `Public To Marine Conversion 2026` (`esriGeometryPolygon`)
- Owner: `NWS.AKQ_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
