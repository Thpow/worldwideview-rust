# Synoptic Weather Stations Current PublicView — Synoptic Weather Stations

WorldWideView Rust data-source package for `arcgis.286482894ef4.l0`.

ArcGIS FeatureServer layer 'SynopticWeatherStations' from 'Synoptic_WeatherStations_Current_PublicView'. Synoptic Weather Station extract of current weather conditions. This represents all weather stations reporting data in California to Synoptic.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=286482894ef442e093b5362d5bef9906
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/Synoptic_WeatherStations_Current_view/FeatureServer
- Layer: `SynopticWeatherStations` (`esriGeometryPoint`)
- Owner: `WFTIIC_DM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
