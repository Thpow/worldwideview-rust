# TN Cases by County — TN COVID19 Confirmed County

WorldWideView Rust data-source package for `arcgis.b59f1354444e.l0`.

ArcGIS FeatureServer layer 'TN_COVID19_ConfirmedCounty' from 'TN Cases by County'. Current day's summary of the COVID-19 situation for Tennessee counties as reported by by the Tennessee Department of Health from March 5, 2020 to the present. Data are updated daily at 5:30 PM central time.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b59f1354444e491198baf5b9dfd775f2
- Service: https://services1.arcgis.com/HLC8bAygObK4fhPW/arcgis/rest/services/TN_Confirmed_Cases_by_County/FeatureServer
- Layer: `TN_COVID19_ConfirmedCounty` (`esriGeometryPolygon`)
- Owner: `tkuhn_myUTK`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
