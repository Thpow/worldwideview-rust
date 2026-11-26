# Parcels — PROP Parcels A

WorldWideView Rust data-source package for `arcgis.7c53bd089413.l245`.

ArcGIS FeatureServer layer 'PROP_PARCELS_A' from 'Parcels'. To show parcels within the City and County of Denver as they are represented graphically. The geometry of this data is not of survey quality and should not be used for survey purposes. It is for general reference purposes only.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7c53bd0894134e80ae1e478c0789bf49
- Service: https://services1.arcgis.com/zdB7qR0BtYrg0Xpl/arcgis/rest/services/ODC_PROP_PARCELS_A/FeatureServer
- Layer: `PROP_PARCELS_A` (`esriGeometryPolygon`)
- Owner: `The_City_and_County_of_Denver`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
