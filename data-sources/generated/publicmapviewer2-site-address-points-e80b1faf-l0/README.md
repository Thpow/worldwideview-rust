# Public Map Viewer2 — Site Address Points

WorldWideView Rust data-source package for `arcgis.e80b1fafe925.l0`.

ArcGIS FeatureServer layer 'Site Address Points' from 'PublicMapViewer2'. An online map viewer for basic parcel, utility, easement and address information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e80b1fafe92545c5be912e5d7487d65f
- Service: https://services6.arcgis.com/JVhcJQfCdTgGR2OL/arcgis/rest/services/PublicMapViewer2/FeatureServer
- Layer: `Site Address Points` (`esriGeometryPoint`)
- Owner: `Aleesha`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
