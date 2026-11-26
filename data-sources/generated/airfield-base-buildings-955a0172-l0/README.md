# Airfield Base — Buildings

WorldWideView Rust data-source package for `arcgis.955a017274ff.l0`.

ArcGIS FeatureServer layer 'Buildings' from 'Airfield Base'. Airfield base map with existing and future layers

- ArcGIS item: https://www.arcgis.com/home/item.html?id=955a017274ff433f9564b9d13dd94a90
- Service: https://services7.arcgis.com/chFtbDhOWTyv6vVj/arcgis/rest/services/Airfield_Base/FeatureServer
- Layer: `Buildings` (`esriGeometryPolygon`)
- Owner: `chelsea.seiterweatherford_dia`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
