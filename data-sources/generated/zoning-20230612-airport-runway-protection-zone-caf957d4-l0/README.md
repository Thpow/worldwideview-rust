# Airport Runway Protection Zone

WorldWideView Rust data-source package for `arcgis.caf957d44d10.l0`.

ArcGIS FeatureServer layer 'Airport Runway Protection Zone' from 'Zoning_20230612'. Update Zoning with Ord 1403

- ArcGIS item: https://www.arcgis.com/home/item.html?id=caf957d44d10488f849f62c12bd37c08
- Service: https://services5.arcgis.com/AQtaKb5EvfD9wl7S/arcgis/rest/services/Zoning_20230612/FeatureServer
- Layer: `Airport Runway Protection Zone` (`esriGeometryPolyline`)
- Owner: `Sandpoint`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
