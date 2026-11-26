# NEFSC Seasonal Management Areas — NEFSC SMA

WorldWideView Rust data-source package for `arcgis.c445a92228fc.l0`.

ArcGIS FeatureServer layer 'NEFSC_SMA' from 'NEFSC_Seasonal_Management_Areas'. Seasonal Management Areas (SMAs) are mandatory speed restricted areas for most vessels 65 feet or longer where they must travel at 10 knots or less in locations along the U.S. East Coast at times of the year when right whales are typically present. More information about these regulations is available here: https://www.fisheries.noaa.gov/national/e

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c445a92228fc4b2a8fa3543f0ad811e3
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/NEFSC_Seasonal_Management_Areas/FeatureServer
- Layer: `NEFSC_SMA` (`esriGeometryPolygon`)
- Owner: `nmfs.nefsc_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
