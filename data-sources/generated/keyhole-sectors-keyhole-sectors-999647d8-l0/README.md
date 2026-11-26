# Keyhole Sectors

WorldWideView Rust data-source package for `arcgis.999647d806e5.l0`.

ArcGIS FeatureServer layer 'Keyhole_Sectors' from 'Keyhole_Sectors'. Sectors based on Keyholes (360 degree 0-2mi, and 33.75 degrees from each cardinal direction)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=999647d806e54458885128efd56e0750
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/Keyhole_Sectors/FeatureServer
- Layer: `Keyhole_Sectors` (`esriGeometryPolygon`)
- Owner: `FEMA_HQ_Preparedness_REPP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
