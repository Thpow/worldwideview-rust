# Historical Tsunami Events: tsunami_events

WorldWideView Rust data-source package for `arcgis.5a44c3d4d465.l0`.

ArcGIS FeatureServer layer 'tsunami_events' from 'Historical Tsunami Events'. A feature layer displaying historical tsunami events from NCEI's Global Historical Tsunami Database.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5a44c3d4d465498993120b70ab568876
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/tsunami_events/FeatureServer
- Layer: `tsunami_events` (`esriGeometryPoint`)
- Owner: `ncei_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
