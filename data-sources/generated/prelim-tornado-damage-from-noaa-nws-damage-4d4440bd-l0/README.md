# Prelim Tornado Damage from NOAA NWS — Damage

WorldWideView Rust data-source package for `arcgis.4d4440bd11f3.l0`.

ArcGIS FeatureServer layer 'Damage' from 'Prelim_Tornado_Damage_from_NOAA_NWS'. This map shows preliminary tornado damage from the May 20, 2013 Moore, OK tornado.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4d4440bd11f3413c860285ce30bfd066
- Service: https://services.arcgis.com/DO4gTjwJVIJ7O9Ca/arcgis/rest/services/Prelim_Tornado_Damage_from_NOAA_NWS/FeatureServer
- Layer: `Damage` (`esriGeometryPolygon`)
- Owner: `archiveDRP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
