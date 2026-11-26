# Aerial Photo Flight Index — FlightPoint 2016

WorldWideView Rust data-source package for `arcgis.0b63d4ad5233.l0`.

ArcGIS FeatureServer layer 'FlightPoint_2016' from 'Aerial Photo Flight Index'. The aerial photo flight index shows the aerial photo and flight information, including photo number, shooting position, photo coverage, date of flight, flying height etc., of the aerial photographs taken by Survey and Mapping Office (SMO). The index is geo-referenced to Hong Kong 1980 Grid System and in FGDB format.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0b63d4ad523344999abb08bbc173575e
- Service: https://services3.arcgis.com/6j1KwZfY2fZrfNMR/arcgis/rest/services/Aerial_Photo_Flight_Index/FeatureServer
- Layer: `FlightPoint_2016` (`esriGeometryPoint`)
- Owner: `esrichinahk`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
