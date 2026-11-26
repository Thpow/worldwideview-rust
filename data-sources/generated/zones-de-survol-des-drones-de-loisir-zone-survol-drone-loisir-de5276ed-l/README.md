# Zones de survol des drones de loisir — Zone survol drone loisir

WorldWideView Rust data-source package for `arcgis.de5276edc849.l0`.

ArcGIS FeatureServer layer 'Zone_survol_drone_loisir' from 'Zones de survol des drones de loisir'. Zones de restrictions de survol pour les drones de loisir selon les conditions particulières publiées à l’Arrêté du 3 décembre 2020 relatif à l’utilisation de l’espace aérien par les aéronefs sans équipage à bord.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=de5276edc84942bba02097cff75672e4
- Service: https://services1.arcgis.com/TZcrgU6CIbqWt9Qv/arcgis/rest/services/zones_survol_drones/FeatureServer
- Layer: `Zone_survol_drone_loisir` (`esriGeometryPolygon`)
- Owner: `explo_carto`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
