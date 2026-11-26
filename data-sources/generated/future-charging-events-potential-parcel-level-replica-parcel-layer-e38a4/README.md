# Future Charging Events Potential - (Parcel Level) — Replica Parcel Layer

WorldWideView Rust data-source package for `arcgis.e38a45416b46.l10`.

ArcGIS FeatureServer layer 'Replica Parcel Layer' from 'Future Charging Events Potential - (Parcel Level)'. This layer is based on Replica source data and symbolized for Trip Count within Parcels. It is used for the WA State Publicly Available EVSE Site Applications. Future Charging Events Potential is based on Trip Count at an individual POI (Point of Interest) so the average number of modeled daily trips. (Calibrated to ground truth sampling data).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e38a45416b46472f9ad0c02f50333e94
- Service: https://services6.arcgis.com/tboeqGwETr5ppr5Q/arcgis/rest/services/Replica_Layers_view/FeatureServer
- Layer: `Replica Parcel Layer` (`esriGeometryPolygon`)
- Owner: `Timmons@WACOM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
