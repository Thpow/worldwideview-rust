# Alquist-Priolo Earthquake Fault Zones — cgs alquist priolo zones

WorldWideView Rust data-source package for `arcgis.a1f74ce1577e.l1`.

ArcGIS FeatureServer layer 'cgs_alquist_priolo_zones' from 'Alquist-Priolo Earthquake Fault Zones'. This feature set represents all Alquist-Priolo Earthquake Fault Zones in the San Francisco Bay Region. This is not a list of all faults in the region, but rather those where there is known potential for surface fault rupture.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a1f74ce1577e4e98854df287d2e84b9d
- Service: https://services3.arcgis.com/i2dkYWmb4wHvYPda/arcgis/rest/services/cgs_alquist_priolo_zones/FeatureServer
- Layer: `cgs_alquist_priolo_zones` (`esriGeometryPolygon`)
- Owner: `orgData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
