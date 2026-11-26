# Wetlands — Env Wetlands nysdec

WorldWideView Rust data-source package for `arcgis.929f4e249a7a.l0`.

ArcGIS FeatureServer layer 'Env_Wetlands_nysdec' from 'Wetlands'. New York State Department of Environmental Conservation tidal and freshwater wetlands.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=929f4e249a7a43f6acda6b78a95a6a36
- Service: https://services2.arcgis.com/dU6jdOIkCUj2UDe9/arcgis/rest/services/Env_Wetlands_nysdec/FeatureServer
- Layer: `Env_Wetlands_nysdec` (`esriGeometryPolygon`)
- Owner: `Putnam_County_NY`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
