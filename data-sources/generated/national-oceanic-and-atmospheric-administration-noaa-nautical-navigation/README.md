# National Oceanic and Atmospheric Administration NOAA Nautical Navigation Aids (Navaid)

WorldWideView Rust data-source package for `arcgis.6fd632108b01.l0`.

ArcGIS FeatureServer layer 'Aids to Navigation' from 'National Oceanic and Atmospheric Administration NOAA Nautical Navigation Aids (NAVAID) Locations'. This data set identifies aids to navigation, or ATONs, such as lights, signals, buoys, and day beacons, that are intended to assist a navigator to determine position or safe course, or to warn of dangers or obstructions to navigation. The U.S. Coast Guard is responsible for ensuring that this network is up to date and functioning properly so recrea

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6fd632108b01400182846b0b0987eaee
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/AtoNs/FeatureServer
- Layer: `Aids to Navigation` (`esriGeometryPoint`)
- Owner: `amber.dashnaw.ctr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
