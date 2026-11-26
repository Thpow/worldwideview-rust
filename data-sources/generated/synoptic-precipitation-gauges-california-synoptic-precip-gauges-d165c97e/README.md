# Synoptic Precipitation Gauges - California — Synoptic Precip Gauges

WorldWideView Rust data-source package for `arcgis.d165c97e9482.l0`.

ArcGIS FeatureServer layer 'Synoptic_Precip_Gauges' from 'Synoptic Precipitation Gauges - California'. Point locations and metadata for synoptic precipitation gauges, including station identity, location, elevation, status, and precipitation summary values. This data updates every 5 minutes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d165c97e9482464795df8bfc0eba6e75
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/Synoptics_Precipitation_Gauges_Last_Hour_Public_View/FeatureServer
- Layer: `Synoptic_Precip_Gauges` (`esriGeometryPoint`)
- Owner: `WFTIIC_DM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
