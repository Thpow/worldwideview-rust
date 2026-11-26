# Wind Arrow — Wind Speed Arrow

WorldWideView Rust data-source package for `arcgis.44e7e6745f1e.l0`.

ArcGIS FeatureServer layer 'Wind Speed Arrow' from 'Wind_Arrow'. This feature layer is to indicate wind direction for each of the nuclear plants in exercises and incidents.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=44e7e6745f1e4393b10da53c833001cd
- Service: https://services5.arcgis.com/ZqUZ99cjRiEOyN05/arcgis/rest/services/Wind_Arrow/FeatureServer
- Layer: `Wind Speed Arrow` (`esriGeometryPolyline`)
- Owner: `msp.seocgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
