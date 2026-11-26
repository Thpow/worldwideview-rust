# Street Centrelines — Street Network

WorldWideView Rust data-source package for `arcgis.560fec412dd0.l0`.

ArcGIS FeatureServer layer 'Street Network' from 'Street Centrelines'. Single line representation of every street in HRM with associated street name, block face ranges and community names

- ArcGIS item: https://www.arcgis.com/home/item.html?id=560fec412dd044b08ae52a8575a215d4
- Service: https://services2.arcgis.com/11XBiaBYA9Ep0yNJ/arcgis/rest/services/StreetNetwork/FeatureServer
- Layer: `Street Network` (`esriGeometryPolyline`)
- Owner: `opendata_HRM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
