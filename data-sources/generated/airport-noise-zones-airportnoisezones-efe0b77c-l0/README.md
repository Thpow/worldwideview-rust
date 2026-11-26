# Airport Noise Zones

WorldWideView Rust data-source package for `arcgis.efe0b77ca7fd.l0`.

ArcGIS FeatureServer layer 'AirportNoiseZones' from 'Airport Noise Zones'. Airport Noise Zones in Lee County, Florida depicted on Lee Plan Map 1-E

- ArcGIS item: https://www.arcgis.com/home/item.html?id=efe0b77ca7fd4f2299a4478b3b2a2863
- Service: https://services2.arcgis.com/LvWGAAhHwbCJ2GMP/arcgis/rest/services/AirportNoiseZones/FeatureServer
- Layer: `AirportNoiseZones` (`esriGeometryPolygon`)
- Owner: `LeeCountyFLGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
