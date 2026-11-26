# Rain Gauge Sites — Site Locations

WorldWideView Rust data-source package for `arcgis.25ef6795dbd5.l0`.

ArcGIS FeatureServer layer 'SiteLocations' from 'RainGaugeSites'. This service contains a layer that shows rain gauge site locations. It also includes tables with precipitation and voltage readings for a unit in each site

- ArcGIS item: https://www.arcgis.com/home/item.html?id=25ef6795dbd542ca8fb78b9b3471cbfa
- Service: https://services1.arcgis.com/tIBLyYZX96jUntYm/arcgis/rest/services/RainGaugeSites/FeatureServer
- Layer: `SiteLocations` (`esriGeometryPoint`)
- Owner: `Nataliya1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
