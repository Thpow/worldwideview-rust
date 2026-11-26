# Utah Open Source Places: OpenSourcePlaces

WorldWideView Rust data-source package for `arcgis.45e25f406226.l0`.

ArcGIS FeatureServer layer 'OpenSourcePlaces' from 'Utah Open Source Places'. These data are a point representation of places of interest in Utah that have been derived from OpenStreetMap (OSM).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=45e25f4062264dc1baa3765e3dbb5d8e
- Service: https://services1.arcgis.com/99lidPhWCzftIe9K/arcgis/rest/services/OpenSourcePlaces/FeatureServer
- Layer: `OpenSourcePlaces` (`esriGeometryPoint`)
- Owner: `UtahAGRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
